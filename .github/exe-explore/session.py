"""Isolated EXE session harness: real non-QA app in per-run dirs, monitored & evidenced."""
from __future__ import annotations

import json
import os
import shutil
import subprocess
import threading
import time
from pathlib import Path

from PIL import Image, ImageChops, ImageGrab, ImageStat

import win32

EXPECTED_PROCS = {"rust-shot.exe", "ffmpeg.exe", "ffprobe.exe"}


class ScenarioFailure(Exception):
    def __init__(self, kind: str, message: str, confirmed: bool = True):
        super().__init__(message)
        self.kind = kind
        self.confirmed = confirmed


def slugify(text: str) -> str:
    return "".join(c if (c.isalnum() or c in "-_") else "-" for c in text.lower())[:70]


def hardlink_or_copy(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    if dst.exists():
        return
    try:
        os.link(src, dst)
    except OSError:
        shutil.copy2(src, dst)


def json_write(path: Path, data) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2), encoding="utf-8")


def read_json_safe(path: Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except Exception:
        return None


def img_diff(a: Image.Image, b: Image.Image) -> dict:
    if a.size != b.size:
        return {"size_mismatch": True, "mean_diff": 255.0, "changed_ratio": 1.0}
    diff = ImageChops.difference(a.convert("RGB"), b.convert("RGB"))
    gray = diff.convert("L")
    st = ImageStat.Stat(gray)
    hist = gray.histogram()
    total = max(1, sum(hist))
    changed = sum(hist[16:]) / total
    return {"size_mismatch": False, "mean_diff": round(st.mean[0], 2), "changed_ratio": round(changed, 4)}


def black_ratio(img: Image.Image) -> float:
    gray = img.convert("L")
    hist = gray.histogram()
    return round(sum(hist[:6]) / max(1, sum(hist)), 4)


def screen_crop(box: tuple[int, int, int, int] | None = None) -> Image.Image:
    return ImageGrab.grab(bbox=box)


def read_all_logs(log_dir: Path, tail_chars: int = 200_000) -> str:
    parts = []
    for p in sorted(log_dir.glob("runtime*.log")):
        try:
            txt = p.read_text(encoding="utf-8", errors="replace")
            parts.append(f"=== {p.name} ===\n" + txt[-tail_chars:])
        except OSError:
            pass
    return "\n".join(parts)


def run_subprocess_capture(args: list[str], timeout: int = 60, env: dict | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(
        args, capture_output=True, text=True, timeout=timeout, env=env, check=False,
    )


def cim_processes_matching(substr: str) -> list[dict]:
    """Query Win32_Process CommandLine for leftovers referencing our isolated path."""
    if not win32.IS_WIN:
        return []
    needle = substr.replace("'", "''")
    script = (
        "Get-CimInstance Win32_Process -Filter \"Name='ffmpeg.exe' or Name='ffprobe.exe'\" "
        f"| Where-Object {{ $_.CommandLine -and $_.CommandLine.Contains('{needle}') }} "
        "| Select-Object ProcessId,Name,CommandLine | ConvertTo-Json -Compress"
    )
    try:
        r = run_subprocess_capture(
            ["powershell", "-NoProfile", "-NonInteractive", "-Command", script], timeout=25,
        )
        if r.returncode != 0 or not r.stdout.strip():
            return []
        data = json.loads(r.stdout)
        return data if isinstance(data, list) else [data]
    except Exception:
        return []


def run_diskpart(script_text: str, work_file: Path, timeout: int = 90) -> tuple[bool, str]:
    work_file.parent.mkdir(parents=True, exist_ok=True)
    work_file.write_text(script_text, encoding="ascii")
    try:
        r = run_subprocess_capture(["diskpart", "/s", str(work_file)], timeout=timeout)
        # diskpart may return exit code 0 even on internal errors; inspect output too
        out = (r.stdout or "") + (r.stderr or "")
        return r.returncode == 0, out[-4000:]
    except Exception as e:
        return False, str(e)


def unused_drive_letter() -> str | None:
    if not win32.IS_WIN:
        return None
    mask = ctypes_get_logical_drives()
    for code in range(ord("Z"), ord("S") - 1, -1):
        if not (mask & (1 << (code - ord("A")))):
            return chr(code)
    return None


def ctypes_get_logical_drives() -> int:
    if not win32.IS_WIN:
        return 0
    k = win32.kernel32
    k.GetLogicalDrives.restype = win32.wintypes.DWORD
    return int(k.GetLogicalDrives())


def free_bytes(path: str) -> int:
    usage = shutil.disk_usage(path)
    return int(usage.free)


class Monitor:
    """Background sampler for liveness, hung windows, PANIC logs, and resource metrics."""

    def __init__(self, root_pid: int, log_dir: Path, ev_dir: Path):
        self.root_pid = root_pid
        self.log_dir = log_dir
        self.ev_dir = ev_dir
        self.stop_event = threading.Event()
        self.thread: threading.Thread | None = None
        self.samples: list[dict] = []
        self.seen_pids: set[int] = {root_pid}
        self.hung_since: dict[int, float] = {}
        self.freeze_events: list[dict] = []
        self.panic_lines: list[str] = []
        self.exited_at: float | None = None
        self.exit_code: int | None = None
        self._log_offsets: dict[str, int] = {}
        self._dump_times: list[float] = []

    def start(self) -> None:
        self.thread = threading.Thread(target=self._loop, daemon=True, name=f"mon-{self.root_pid}")
        self.thread.start()

    def stop(self) -> None:
        self.stop_event.set()
        if self.thread:
            self.thread.join(timeout=5)

    def _scan_logs(self) -> None:
        try:
            for p in sorted(self.log_dir.glob("runtime*.log")):
                key = str(p)
                size = p.stat().st_size
                off = self._log_offsets.get(key, 0)
                if size < off:
                    off = 0
                with p.open("rb") as f:
                    f.seek(off)
                    chunk = f.read(512_000)
                    self._log_offsets[key] = f.tell()
                text = chunk.decode("utf-8", errors="replace")
                for line in text.splitlines():
                    if " PANIC " in line or " PANIC |" in line or line.endswith(" PANIC"):
                        if line not in self.panic_lines:
                            self.panic_lines.append(line)
        except OSError:
            pass

    def _loop(self) -> None:
        t0 = time.monotonic()
        while not self.stop_event.is_set():
            now = time.monotonic()
            procs = win32.snapshot_processes()
            tree = win32.descendants_of(self.root_pid, procs)
            self.seen_pids.update(tree)
            alive = win32.process_alive(self.root_pid)
            if not alive and self.exited_at is None:
                self.exited_at = now - t0
                self.exit_code = win32.process_exit_code(self.root_pid)

            root_s = win32.sample_process(self.root_pid, "rust-shot.exe")
            tot_ws = 0.0
            tot_priv = 0.0
            proc_count = 0
            for s in win32.sample_tree(self.root_pid, procs):
                tot_ws += s.working_set_mb
                tot_priv += s.private_mb
                proc_count += 1

            hung_windows = []
            for w in win32.windows_for_pid(self.root_pid, only_visible=True):
                if w.hung:
                    hung_windows.append(w.hwnd)
            cur_set = set(hung_windows)
            for h in list(self.hung_since):
                if h not in cur_set:
                    self.hung_since.pop(h, None)
            for h in cur_set:
                self.hung_since.setdefault(h, now - t0)

            long_hung = [(h, round(now - t0 - st, 2)) for h, st in self.hung_since.items() if now - t0 - st >= 3.0]
            if long_hung:
                # Windows IsHungAppWindow already requires ~5s of non-responsiveness; +3s streak.
                already = any(e["hwnd"] in cur_set and (now - t0 - e["t_rel"]) < 60 for e in self.freeze_events)
                if not already:
                    ev = {
                        "type": "freeze", "t_rel": round(now - t0, 2),
                        "hwnd": long_hung[0][0], "hung_extra_s": long_hung[0][1],
                        "detail": f"IsHungAppWindow lien tuc ({len(long_hung)} cua so)",
                    }
                    self.freeze_events.append(ev)
                    try:
                        shot = self.ev_dir / f"freeze-{round(now - t0, 1)}.png"
                        screen_crop().save(shot)
                        ev["screenshot"] = str(shot)
                    except Exception as e:
                        ev["screenshot_error"] = str(e)
                    if now - (self._dump_times[-1] if self._dump_times else -100) > 20:
                        self._dump_times.append(now)
                        dump = self.ev_dir / f"hang-{self.root_pid}-{round(now - t0)}.dmp"
                        if win32.write_minidump(self.root_pid, str(dump)):
                            ev["minidump"] = str(dump)

            self.samples.append({
                "t": round(now - t0, 2), "alive": alive, "proc_count": proc_count,
                "root_ws_mb": root_s.working_set_mb if root_s else 0,
                "root_private_mb": root_s.private_mb if root_s else 0,
                "root_cpu_s": root_s.cpu_seconds if root_s else 0,
                "handles": root_s.handles if root_s else 0,
                "gdi": root_s.gdi if root_s else 0,
                "user": root_s.user if root_s else 0,
                "tree_ws_mb": round(tot_ws, 1), "tree_private_mb": round(tot_priv, 1),
                "hung": sorted(cur_set),
            })
            self._scan_logs()
            self.stop_event.wait(0.4)

    def summary(self) -> dict:
        alive_samples = [s for s in self.samples if s["alive"]]
        first = alive_samples[:10]
        last = alive_samples[-10:]

        def avg(items, k):
            return round(sum(x[k] for x in items) / len(items), 1) if items else 0.0

        return {
            "samples": len(self.samples),
            "exit_early": self.exited_at is not None,
            "exit_t_rel": round(self.exited_at, 2) if self.exited_at is not None else None,
            "exit_code": self.exit_code,
            "max_root_ws_mb": max((s["root_ws_mb"] for s in self.samples), default=0),
            "first_avg_gdi": avg(first, "gdi"), "last_avg_gdi": avg(last, "gdi"),
            "first_avg_user": avg(first, "user"), "last_avg_user": avg(last, "user"),
            "first_avg_handles": avg(first, "handles"), "last_avg_handles": avg(last, "handles"),
            "first_avg_root_ws": avg(first, "root_ws_mb"), "last_avg_root_ws": avg(last, "root_ws_mb"),
            "max_tree_ws_mb": max((s["tree_ws_mb"] for s in self.samples), default=0),
            "freeze_count": len(self.freeze_events),
            "freezes": self.freeze_events,
            "panic_lines": self.panic_lines[-10:],
            "last_samples": self.samples[-8:],
        }


class AppSession:
    def __init__(self, env_root: Path, ev_dir: Path, exe_src: Path, ff_src: Path,
                 name: str, prefs_extra: dict | None = None, env_extra: dict | None = None,
                 omit_bundled_ffmpeg: bool = False, corrupt_ffmpeg: bool = False,
                 strip_ffmpeg_from_path: bool = False, memory_limit_mb: int | None = None,
                 reuse_config_from: Path | None = None, ready_timeout: float = 30.0):
        self.env_root = env_root
        self.ev_dir = ev_dir
        self.ev_dir.mkdir(parents=True, exist_ok=True)
        self.name = name
        self.photo_dir = env_root / "photo"
        self.video_dir = env_root / "video"
        self.config_dir = env_root / "config"
        self.log_dir = env_root / "log"
        self.tmp_dir = env_root / "tmp"
        for d in (self.photo_dir, self.video_dir, self.config_dir, self.log_dir, self.tmp_dir,
                  env_root / "appdata", env_root / "localappdata"):
            d.mkdir(parents=True, exist_ok=True)
        if reuse_config_from:
            for f in ("preferences.json", "preferences.json.bak"):
                src = reuse_config_from / f
                if src.exists():
                    shutil.copy2(src, self.config_dir / f)

        bin_dir = env_root / "bin"
        bin_dir.mkdir(parents=True, exist_ok=True)
        self.exe_path = bin_dir / "rust-shot.exe"
        if not self.exe_path.exists():
            hardlink_or_copy(exe_src, self.exe_path)
        if not omit_bundled_ffmpeg:
            ff_dir = bin_dir / "ffmpeg"
            ff_dir.mkdir(exist_ok=True)
            if ff_src.exists():
                for f in ff_src.iterdir():
                    if f.is_file() and f.name.lower() in ("ffmpeg.exe", "ffprobe.exe"):
                        dst = ff_dir / f.name
                        if dst.exists():
                            dst.unlink()
                        if corrupt_ffmpeg and f.name.lower() == "ffmpeg.exe":
                            # Write a brand-new truncated file (never touch shared hardlinks).
                            dst.write_bytes(f.read_bytes()[:65536])
                        else:
                            hardlink_or_copy(f, dst)

        # Optional software OpenGL (Mesa3D llvmpipe) staged next to rust-shot.exe only,
        # for CI VMs whose display adapter only provides Microsoft OpenGL 1.1.
        mesa_dir = os.environ.get("EXE_EXPLORE_MESA_DIR", "")
        if mesa_dir and Path(mesa_dir).is_dir():
            for dll in sorted(Path(mesa_dir).glob("*.dll")):
                dst = bin_dir / dll.name
                if not dst.exists():
                    hardlink_or_copy(dll, dst)

        self.base_prefs = {
            "schema_version": 2,
            "directories": [str(self.photo_dir), str(self.video_dir)],
            "save_image": True,
            "copy": False,
            "flash": False,
            "preview": False,
            "delay": 0,
            "remember_position": True,
            "position": [520, 60],
            "motion": "full",
            "reduce_motion": False,
            "temp_dir": str(self.tmp_dir),
        }
        if prefs_extra:
            self._deep_update(self.base_prefs, prefs_extra)
        if not (self.config_dir / "preferences.json").exists() or prefs_extra:
            json_write(self.config_dir / "preferences.json", self.base_prefs)

        self.env_overrides = {
            "RUST_SHOT_CONFIG": str(self.config_dir),
            "RUST_SHOT_LOG_DIR": str(self.log_dir),
            "APPDATA": str(env_root / "appdata"),
            "LOCALAPPDATA": str(env_root / "localappdata"),
            "TEMP": str(self.tmp_dir),
            "TMP": str(self.tmp_dir),
        }
        if mesa_dir and Path(mesa_dir).is_dir():
            self.env_overrides["GALLIUM_DRIVER"] = "llvmpipe"
            self.env_overrides["LP_NUM_THREADS"] = "4"
        if strip_ffmpeg_from_path:
            cur_path = os.environ.get("PATH", "")
            clean_entries = []
            for entry in cur_path.split(";"):
                if not entry:
                    continue
                if (Path(entry) / "ffmpeg.exe").exists():
                    continue
                clean_entries.append(entry)
            self.env_overrides["PATH"] = ";".join(clean_entries)
        if env_extra:
            self.env_overrides.update({k: str(v) for k, v in env_extra.items()})

        self.memory_limit_mb = memory_limit_mb
        self.ready_timeout = ready_timeout
        self.app: win32.LaunchedProcess | None = None
        self.pid = 0
        self.hwnd = 0
        self.monitor: Monitor | None = None
        self.actions: list[dict] = []
        self.notes: list[str] = []
        self.started_mono = time.monotonic()
        self.nav_w = 406.0
        self._step_idx = 0

    @staticmethod
    def _deep_update(base: dict, extra: dict) -> None:
        for k, v in extra.items():
            if isinstance(v, dict) and isinstance(base.get(k), dict):
                AppSession._deep_update(base[k], v)
            else:
                base[k] = v

    def start(self, expect_visible: bool = True) -> None:
        self.stdout_file = str(self.ev_dir / "child-stdout.txt")
        self.stderr_file = str(self.ev_dir / "child-stderr.txt")
        self.app = win32.launch_in_job(
            str(self.exe_path), [], str(self.env_root), self.env_overrides,
            win32.JobHandle(memory_limit_mb=self.memory_limit_mb),
            stdout_path=self.stdout_file, stderr_path=self.stderr_file,
        )
        self.pid = self.app.pid
        self.monitor = Monitor(self.pid, self.log_dir, self.ev_dir)
        self.monitor.start()
        deadline = time.monotonic() + self.ready_timeout
        info = None
        while time.monotonic() < deadline:
            if not win32.process_alive(self.pid):
                time.sleep(0.5)
                tail = read_all_logs(self.log_dir, 6000)
                try:
                    err_txt = Path(self.stderr_file).read_text(encoding="utf-8", errors="replace")[-3000:]
                except Exception:
                    err_txt = "<no stderr file>"
                try:
                    out_txt = Path(self.stdout_file).read_text(encoding="utf-8", errors="replace")[-1500:]
                except Exception:
                    out_txt = "<no stdout file>"
                code = win32.process_exit_code(self.pid)
                msg = f"EXE thoat som khi khoi dong (exit={code}).\nSTDERR:\n{err_txt}\nSTDOUT:\n{out_txt}\nLog tail:\n{tail[-1200:]}"
                is_panic = ("PANIC" in tail) or ("panicked at" in err_txt)
                raise ScenarioFailure("crash_startup", msg, is_panic)
            inst = read_json_safe(self.config_dir / "instance.json")
            if inst and inst.get("pid") == self.pid and inst.get("hwnd"):
                info = inst
                self.hwnd = int(inst["hwnd"])
                break
            time.sleep(0.15)
        if not info:
            raise ScenarioFailure("startup_hang", f"Khong nhan duoc instance.json hwnd sau {self.ready_timeout}s", False)

        # Wait for window to be laid out; if app started hidden, use real Show hotkey.
        vis_deadline = time.monotonic() + 14
        next_show_at = time.monotonic() + 4.0
        while time.monotonic() < vis_deadline:
            wins = [w for w in win32.windows_for_pid(self.pid, only_visible=True) if w.hwnd == self.hwnd]
            if wins and wins[0].width >= 200 and wins[0].height >= 40:
                self.nav_w = float(wins[0].width)
                break
            if expect_visible and time.monotonic() >= next_show_at:
                win32.press_combo("ctrl+shift+space")
                next_show_at = time.monotonic() + 4.0
            time.sleep(0.25)
        time.sleep(1.2)  # settle animations / tray init
        self.screenshot("startup")

    def alive(self) -> bool:
        return win32.process_alive(self.pid)

    def windows(self) -> list[win32.WindowInfo]:
        return win32.windows_for_pid(self.pid, only_visible=True)

    def main_window(self) -> win32.WindowInfo | None:
        for w in win32.windows_for_pid(self.pid, only_visible=False):
            if w.hwnd == self.hwnd:
                return w
        return None

    def bar_geometry(self) -> dict:
        w = self.main_window()
        if w is None:
            return {"visible": False}
        # Track measured idle bar width so panel expansion doesn't skew offsets.
        if 40 <= w.height <= 54 and 250 <= w.width <= 560:
            self.nav_w = float(w.width)
        # Source: controls.rs subtracts CLOSE_SLOT (36px) for close icon BEFORE NavLayout;
        # close itself sits at outer width - 23 (see state.rs CLOSE_SLOT=36).
        bw = self.nav_w
        w_nav = max(0.0, bw - 36.0)
        expand = max(0.0, min(1.0, (w_nav - 124.0) / 282.0))
        center = 25.0 + 29.0 * expand
        step = 36.0 + 50.0 * expand
        shift = max(-8.0, min(132.0, w_nav - 406.0))
        offsets = {
            "photo": center,
            "video": center + step,
            "folder": 312.0 + shift,
            "settings": 348.0 + shift,
            "close": bw - 23.0,
        }
        win_vis = w.visible and w.width > 100
        return {
            "visible": win_vis, "w": w.width, "h": w.height,
            "left": w.left, "top": w.top, "hwnd": w.hwnd,
            "bar_w": bw, "offsets": offsets,
        }

    def bar_pos(self, target: str) -> tuple[int, int]:
        bg = self.bar_geometry()
        if not bg.get("visible"):
            self.show_bar()
            time.sleep(0.5)
            bg = self.bar_geometry()
        offs = bg["offsets"]
        if target not in offs:
            raise ValueError(f"Unknown bar target {target!r}")
        return (round(bg["left"] + offs[target]), round(bg["top"] + 24))

    def panel_screen_origin(self, panel_w: float = 580.0) -> tuple[int, int]:
        # Source: state.rs panel_anchor(width) uses w = width - CLOSE_SLOT(36), and
        # layout.rs places panel below nav at y = nav.y + HEIGHT(48) + 6, with
        # window.left == nav.x whenever panel.x >= nav.x (true for Settings/Folder here).
        bg = self.bar_geometry()
        w = bg.get("bar_w", self.nav_w)
        w_nav = max(0.0, w - 36.0)
        folder_anchor = 312.0 + max(-8.0, min(96.0, w_nav - 406.0))
        anchor_off = folder_anchor + 36.0 if panel_w >= 500 else folder_anchor
        sw, sh = win32.screen_size()
        px = int(round(bg["left"] + anchor_off - panel_w / 2))
        px = max(0, min(sw - int(panel_w), px))
        py = int(round(bg["top"] + 48 + 6))
        return (px, py)

    def focus_bar(self) -> None:
        mw = self.main_window()
        if mw and mw.visible:
            win32.focus_window(mw.hwnd)

    def show_bar(self) -> None:
        win32.press_combo("ctrl+shift+space")
        time.sleep(0.5)

    # ---- actions (recorded so sequences can be shrunk and replayed) --------

    def do(self, act: dict, record: bool = True) -> None:
        if record:
            self.actions.append(act)
        op = act["op"]
        if op == "hotkey":
            win32.press_combo(act["combo"])
            time.sleep(act.get("after", 0.25))
        elif op == "key":
            self.focus_bar()
            win32.press_combo(act["combo"])
            time.sleep(act.get("after", 0.2))
        elif op == "esc":
            self.focus_bar()
            for _ in range(act.get("times", 1)):
                win32.press_combo("esc")
                time.sleep(0.12)
        elif op == "click_bar":
            x, y = self.bar_pos(act["target"])
            x += int(act.get("xoff", 0))
            win32.click(x, y)
            time.sleep(act.get("after", 0.4))
        elif op == "click_rel_bar":
            bg = self.bar_geometry()
            x = round(bg.get("left", 0) + act["rx"])
            y = round(bg.get("top", 0) + act["ry"])
            win32.click(x, y)
            time.sleep(act.get("after", 0.35))
        elif op == "click_rel_panel":
            pw = float(act.get("panel_w", 580))
            px, py = self.panel_screen_origin(pw)
            x, y = round(px + act["rx"]), round(py + act["ry"])
            win32.click(x, y)
            time.sleep(act.get("after", 0.4))
        elif op == "click_screen":
            win32.click(int(act["x"]), int(act["y"]), act.get("button", "left"))
            time.sleep(act.get("after", 0.3))
        elif op == "double_click_screen":
            win32.double_click(int(act["x"]), int(act["y"]))
            time.sleep(act.get("after", 0.35))
        elif op == "drag_screen":
            win32.drag(int(act["x1"]), int(act["y1"]), int(act["x2"]), int(act["y2"]))
            time.sleep(act.get("after", 0.4))
        elif op == "hover_sweep":
            bg = self.bar_geometry()
            x0, y0 = bg.get("left", 500), bg.get("top", 60)
            for i in range(8):
                x = round(x0 + 10 + (bg.get("bar_w", 400) - 20) * i / 7)
                win32.move_mouse(x, y0 + 24)
                time.sleep(0.05)
            time.sleep(0.2)
        elif op == "wheel":
            bg = self.bar_geometry()
            win32.scroll_wheel(bg.get("left", 500) + 120, bg.get("top", 60) + 100, int(act.get("clicks", -3)))
            time.sleep(0.25)
        elif op == "wm_close":
            mw = self.main_window()
            if mw:
                win32.close_window_graceful(mw.hwnd)
            time.sleep(0.4)
        elif op == "sleep":
            time.sleep(float(act.get("seconds", 0.5)))
        elif op == "screenshot":
            self.screenshot(act.get("tag", f"act{self._step_idx}"))
        else:
            raise ValueError(f"Unknown action op: {op}")

    def replay(self, actions: list[dict]) -> None:
        for act in actions:
            self.do(act, record=False)

    # ---- evidence & assertions --------------------------------------------

    def screenshot(self, tag: str, box=None) -> str:
        self._step_idx += 1
        path = self.ev_dir / f"{self._step_idx:03d}-{slugify(tag)}.png"
        try:
            img = screen_crop(box)
            img.save(path)
            return str(path)
        except Exception as e:
            return f"<screenshot failed: {e}>"

    def save_evidence(self, extra: dict) -> None:
        json_write(self.ev_dir / "state.json", {
            "name": self.name, "pid": self.pid, "hwnd": self.hwnd,
            "windows": [w.to_dict() for w in self.windows()],
            "bar": self.bar_geometry(),
            "notes": self.notes,
            **extra,
        })
        log_text = read_all_logs(self.log_dir)
        (self.ev_dir / "runtime.log.txt").write_text(log_text, encoding="utf-8")
        prefs = self.config_dir / "preferences.json"
        if prefs.exists():
            shutil.copy2(prefs, self.ev_dir / "preferences.json")
        mon_json = self.monitor.ev_dir / "monitor-samples.json" if self.monitor else None
        if self.monitor and mon_json:
            json_write(mon_json, self.monitor.samples)

    def assert_alive_and_sane(self, context: str = "", require_unhung: bool = True) -> None:
        if not self.alive():
            code = win32.process_exit_code(self.pid)
            tail = read_all_logs(self.log_dir, 4000)[-1200:]
            shot = self.screenshot("unexpected-exit")
            raise ScenarioFailure(
                "crash_or_exit", f"EXE da thoat ngoai y muon ({context}) exit={code}. Anh: {shot}\nLog: {tail[-800:]}",
            )
        logs = read_all_logs(self.log_dir, 200_000)
        panics = [ln for ln in logs.splitlines() if " PANIC " in ln]
        if panics:
            raise ScenarioFailure("panic", f"Runtime log co PANIC ({context}): {panics[-2:]}")
        if require_unhung and self.monitor and self.monitor.freeze_events:
            ev = self.monitor.freeze_events[-1]
            raise ScenarioFailure("freeze", f"Freeze UI ({context}): {ev['detail']}, hwnd={ev['hwnd']}")

    def ffmpeg_pids(self) -> list[int]:
        """Fast Toolhelp32 check: dedicated isolated runner VM has no unrelated ffmpeg."""
        procs = win32.snapshot_processes()
        return [p["pid"] for p in procs if p["name"].lower() in ("ffmpeg.exe", "ffprobe.exe")]

    def wait_no_ffmpeg(self, timeout: float = 25.0) -> bool:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            if not self.ffmpeg_pids():
                return True
            time.sleep(0.4)
        return not self.ffmpeg_pids()

    def new_files_since(self, folder: Path, exts: tuple[str, ...], t0: float) -> list[Path]:
        out = []
        if not folder.exists():
            return out
        for p in folder.rglob("*"):
            if p.is_file() and p.suffix.lower() in exts:
                try:
                    if p.stat().st_mtime >= t0 - 1.0:
                        out.append(p)
                except OSError:
                    pass
        return out

    def capture_photo(self, box: tuple[int, int, int, int] | None = None,
                      timeout: float = 22.0, tag: str = "photo", expect_success: bool = True) -> Path | None:
        sw, sh = win32.screen_size()
        if box is None:
            x1 = max(80, sw // 2 - 260)
            y1 = max(180, sh // 2 - 180)
            box = (x1, y1, min(sw - 60, x1 + 520), min(sh - 120, y1 + 360))
        before = {p.resolve() for p in self.photo_dir.rglob("*") if p.is_file()}
        t0 = time.time()
        self.do({"op": "hotkey", "combo": "ctrl+shift+s", "after": 0.7})
        self.do({"op": "drag_screen", "x1": box[0], "y1": box[1], "x2": box[2], "y2": box[3], "after": 0.3})
        deadline = time.monotonic() + timeout
        found: Path | None = None
        while time.monotonic() < deadline:
            self.assert_alive_and_sane(f"capture_photo {tag}")
            candidates = [p for p in self.photo_dir.rglob("*.png") if p.resolve() not in before]
            candidates += [p for p in self.photo_dir.rglob("*.jpg") if p.resolve() not in before]
            candidates += [p for p in self.photo_dir.rglob("*.jpeg") if p.resolve() not in before]
            candidates = sorted(set(candidates), key=lambda p: p.stat().st_mtime, reverse=True)
            stable = None
            for c in candidates:
                s1 = c.stat().st_size
                if s1 < 2000:
                    continue
                time.sleep(0.25)
                try:
                    if c.stat().st_size == s1:
                        stable = c
                        break
                except OSError:
                    pass
            if stable is not None:
                found = stable
                break
            time.sleep(0.4)
        self.screenshot(f"{tag}-after")
        if expect_success and found is None:
            raise ScenarioFailure("photo_not_saved", f"Chup vung {box} nhung khong co PNG moi trong {timeout}s ({tag})")
        return found

    def validate_png(self, path: Path, expect_w: int | None = None, expect_h: int | None = None,
                     size_tol: int = 64) -> dict:
        try:
            with Image.open(path) as im:
                im.load()
                w, h = im.size
                st = ImageStat.Stat(im.convert("L"))
                stddev = round(st.stddev[0], 2)
        except Exception as e:
            raise ScenarioFailure("bad_image", f"File PNG hong khong mo duoc {path.name}: {e}")
        if stddev < 1.0:
            raise ScenarioFailure("blank_image", f"Anh chup toan mot mau (stddev={stddev}) {path.name}")
        if expect_w is not None and abs(w - expect_w) > size_tol:
            raise ScenarioFailure("wrong_crop_size", f"Anh rong {w}px lech target {expect_w}px qua muc (tol {size_tol})")
        if expect_h is not None and abs(h - expect_h) > size_tol:
            raise ScenarioFailure("wrong_crop_size", f"Anh cao {h}px lech target {expect_h}px qua muc (tol {size_tol})")
        return {"file": path.name, "w": w, "h": h, "stddev": stddev, "bytes": path.stat().st_size}

    def probe_mp4(self, path: Path, ffprobe_exe: Path) -> dict:
        r = run_subprocess_capture([
            str(ffprobe_exe), "-v", "error", "-show_entries",
            "format=duration:stream=codec_type,codec_name,width,height",
            "-of", "json", str(path),
        ], timeout=40)
        if r.returncode != 0:
            raise ScenarioFailure("corrupt_video", f"ffprobe loi tren {path.name}: {r.stderr[-400:]}")
        try:
            info = json.loads(r.stdout)
        except Exception as e:
            raise ScenarioFailure("corrupt_video", f"ffprobe JSON loi: {e}")
        streams = info.get("streams") or []
        dur = float((info.get("format") or {}).get("duration") or 0.0)
        if not streams or dur <= 0.0:
            raise ScenarioFailure("empty_video", f"Video khong co stream hoac duration=0: {info}")
        return {"file": path.name, "duration": round(dur, 3), "streams": len(streams), "bytes": path.stat().st_size}

    def stop_if_recording(self) -> bool:
        had_ff = bool(self.ffmpeg_pids())
        if had_ff:
            # HotkeyVideoKey stops video when jobs.video is active.
            self.do({"op": "hotkey", "combo": "ctrl+shift+r", "after": 0.5})
            deadline = time.monotonic() + 30
            while time.monotonic() < deadline and self.ffmpeg_pids():
                time.sleep(0.5)
        self.do({"op": "esc", "times": 2})
        return had_ff

    def recovery_sanity(self) -> dict:
        """Prove app still works after faults/chaos: recover UI, then take a photo."""
        self.stop_if_recording()
        self.do({"op": "esc", "times": 4})
        self.show_bar()
        time.sleep(0.8)
        self.assert_alive_and_sane("recovery sanity pre-capture")
        p = self.capture_photo(tag="recovery-sanity")
        return self.validate_png(p, size_tol=70)

    def cleanup(self) -> dict:
        res = {"leftover_pids": [], "leftover_ffmpeg_cmdline": [], "cleanup_killed": []}
        win32.release_all_inputs()
        if self.monitor:
            self.monitor.stop()
        try:
            self.screenshot("final-state")
        except Exception:
            pass
        seen = set(self.monitor.seen_pids) if self.monitor else set()
        if self.app:
            self.app.close()  # TerminateJobObject + wait + close handles
        deadline = time.monotonic() + 6
        while time.monotonic() < deadline:
            procs = {p["pid"]: p for p in win32.snapshot_processes()}
            alive_seen = [pid for pid in seen if pid in procs and procs[pid]["name"].lower() in EXPECTED_PROCS]
            cmd_orphans = cim_processes_matching(str(self.env_root))
            if not alive_seen and not cmd_orphans:
                break
            time.sleep(0.5)
        procs = {p["pid"]: p for p in win32.snapshot_processes()}
        for pid in seen:
            if pid in procs and procs[pid]["name"].lower() in EXPECTED_PROCS:
                res["leftover_pids"].append({"pid": pid, "name": procs[pid]["name"]})
                if win32.kill_process(pid):
                    res["cleanup_killed"].append(pid)
        for item in cim_processes_matching(str(self.env_root)):
            res["leftover_ffmpeg_cmdline"].append({"pid": item.get("ProcessId"), "name": item.get("Name")})
            pid = int(item.get("ProcessId") or 0)
            if pid and win32.kill_process(pid):
                res["cleanup_killed"].append(pid)
        try:
            self.save_evidence({"cleanup": res})
        except Exception as e:
            (self.ev_dir / "cleanup-error.txt").write_text(str(e), encoding="utf-8")
        return res
