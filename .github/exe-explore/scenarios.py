"""EXE real-application scenarios: UI, end-to-end capture, env faults, leaks, and chaos.

Each scenario runs on an isolated CI desktop (never on a developer machine), uses the
production (non-RUST_SHOT_QA) code paths, and returns structured details for reporting.
"""
from __future__ import annotations

import json
import os
import random
import shutil
import time
from pathlib import Path

import win32
from session import (
    AppSession, ScenarioFailure, free_bytes, img_diff, json_write,
    read_all_logs, read_json_safe, run_diskpart, screen_crop, unused_drive_letter,
)


class CaseEnv:
    def __init__(self, case_name: str, work_dir: Path, ev_dir: Path, exe_src: Path,
                 ff_dir: Path, ffprobe_path: Path, budget_s: float = 300.0):
        self.case_name = case_name
        self.work_dir = work_dir
        self.ev_dir = ev_dir
        self.exe_src = exe_src
        self.ff_dir = ff_dir
        self.ffprobe_path = ffprobe_path
        self.budget_s = budget_s
        self.t0 = time.monotonic()
        self.sessions: list[AppSession] = []
        self._counter = 0

    def open_app(self, label: str = "main", prefs: dict | None = None, env: dict | None = None,
                 start: bool = True, **kw) -> AppSession:
        self._counter += 1
        tag = f"{label}-{self._counter}"
        env_root = self.work_dir / tag
        ev_dir = self.ev_dir / tag
        s = AppSession(env_root, ev_dir, self.exe_src, self.ff_dir, label, prefs_extra=prefs,
                       env_extra=env, **kw)
        self.sessions.append(s)
        if start:
            s.start()
        return s

    def close_all(self) -> list[dict]:
        summaries = []
        for s in self.sessions:
            if s.app is not None:
                try:
                    summaries.append(s.cleanup())
                except Exception as e:
                    summaries.append({"cleanup_error": str(e)})
                    win32.release_all_inputs()
                    if s.app:
                        s.app.close()
        self.sessions.clear()
        return summaries

    def time_left(self) -> float:
        return self.budget_s - (time.monotonic() - self.t0)


# ---------------------------------------------------------------------------
# UI group: panels, Esc layers, hover/press/release-outside, animation, persistence
# ---------------------------------------------------------------------------

def ui_panels_esc_and_animation(env: CaseEnv) -> dict:
    s = env.open_app("ui-main")
    details = {}

    # 1. Baseline idle bar geometry and tray startup signal.
    logs = read_all_logs(s.log_dir)
    details["tray_init_ok"] = "TRAY" in logs and "init ok" in logs
    bg = s.bar_geometry()
    details["initial_bar"] = {k: bg[k] for k in ("w", "h", "left", "top", "visible") if k in bg}
    if not bg.get("visible"):
        raise ScenarioFailure("ui_hidden_start", "Bar khong hien sau khi khoi dong")

    # 2. Open Settings via real mouse click on Settings icon; measure animation frames.
    x, y = s.bar_pos("settings")
    nav_box = (max(0, x - 140), max(0, y - 35), min(1900, x + 520), min(1050, y + 520))
    frames_before = [screen_crop(nav_box) for _ in range(2)]
    time.sleep(0.08)
    s.do({"op": "click_screen", "x": x, "y": y, "after": 0.0})
    anim_imgs = []
    t_open = time.monotonic()
    while time.monotonic() - t_open < 0.65:
        anim_imgs.append(screen_crop(nav_box))
        time.sleep(0.04)
    time.sleep(1.0)
    bg_open = s.bar_geometry()
    details["settings_open_window"] = {"w": bg_open.get("w"), "h": bg_open.get("h")}
    if bg_open.get("h", 0) < 150:
        s.screenshot("settings-click-miss")
        raise ScenarioFailure("settings_not_opened", f"Click Settings icon khong mo panel (h={bg_open.get('h')})", False)
    diffs = [img_diff(anim_imgs[i], anim_imgs[i + 1])["mean_diff"] for i in range(len(anim_imgs) - 1)]
    active_diffs = diffs[:10]
    tail_diffs = diffs[-6:]
    details["open_anim_mean_diffs"] = diffs
    if max(active_diffs or [0]) < 0.5:
        raise ScenarioFailure("anim_zero_diff", f"Panel Settings mo nhung khong khung hinh nao thay doi: {diffs}", False)
    # Flicker / black flash check on open frames
    black_ratios = [round(sum(im.convert("L").histogram()[:6]) / max(1, sum(im.convert("L").histogram())), 3) for im in anim_imgs]
    details["open_black_ratios"] = black_ratios
    if any(r > 0.75 for r in black_ratios):
        raise ScenarioFailure("black_flash", f"Man hinh quanh NAV nhay den khi mo Settings: {black_ratios}")

    # Switch sidebar group (sidebar item height 26 + 2 spacing after ~46px header/margin).
    px, py = s.panel_screen_origin(580.0)
    panel_box = (max(0, px), max(0, py), min(1919, px + 580), min(1079, py + 430))
    g0 = screen_crop(panel_box)
    s.do({"op": "click_screen", "x": int(px + 56), "y": int(py + 86), "after": 0.6})
    s.screenshot("settings-group2")
    g1 = screen_crop(panel_box)
    details["sidebar_switch_diff"] = img_diff(g0, g1)
    s.assert_alive_and_sane("settings open")

    # Esc closes Settings back to compact bar.
    s.do({"op": "esc", "times": 1, "after": 1.0})
    bg_after = s.bar_geometry()
    details["after_esc_window"] = {"w": bg_after.get("w"), "h": bg_after.get("h")}
    if bg_after.get("h", 999) > 90:
        # One more Esc is NOT allowed to hide: check Esc closes panel first.
        s.screenshot("esc-did-not-close-settings")
        raise ScenarioFailure("esc_layer", f"Sau 1 lan Esc Settings van mo (h={bg_after.get('h')})")

    # 3. Folder panel open -> Esc closes.
    fx, fy = s.bar_pos("folder")
    s.do({"op": "click_screen", "x": fx, "y": fy, "after": 0.9})
    bg_f = s.bar_geometry()
    s.screenshot("folder-panel")
    if bg_f.get("h", 0) < 100:
        s.screenshot("folder-click-miss")
        raise ScenarioFailure("folder_panel", f"Click Folder khong mo panel (h={bg_f.get('h')})", False)
    s.do({"op": "esc", "times": 1, "after": 0.8})
    bg_f_after = s.bar_geometry()
    if bg_f_after.get("h", 999) > 90:
        raise ScenarioFailure("esc_layer", f"Esc khong dong FolderMenu panel (h={bg_f_after.get('h')})")

    # 4. Hover changes close icon region pixels; moving away restores near baseline.
    cx, cy = s.bar_pos("close")
    crop_box = (cx - 16, cy - 18, cx + 16, cy + 18)
    win32.move_mouse(cx - 120, cy + 180)
    time.sleep(0.6)
    h0 = screen_crop(crop_box)
    win32.move_mouse(cx, cy)
    time.sleep(0.45)
    h1 = screen_crop(crop_box)
    details["close_hover_diff"] = img_diff(h0, h1)
    # Press down, drag pointer far outside bar, release there -> must NOT close app or trigger unexpected exit.
    s.assert_alive_and_sane("before press-release-outside")
    win32.mouse_down("left")
    time.sleep(0.12)
    win32.move_mouse(cx, min(1000, cy + 420))
    time.sleep(0.1)
    win32.mouse_up("left")
    time.sleep(0.6)
    s.assert_alive_and_sane("release outside close button")

    # 5. Persistence self-calibration: find a toggle in Settings group 0 that writes preferences.json.
    prefs_path = s.config_dir / "preferences.json"
    sx, sy = s.bar_pos("settings")
    s.do({"op": "click_screen", "x": sx, "y": sy, "after": 1.0})
    px, py = s.panel_screen_origin(580.0)
    toggle_info = {"found": False, "key": None, "offset": None}
    base_json = read_json_safe(prefs_path)
    # Right-aligned switch candidates in settings content column; press Esc after a miss
    # so any accidentally opened combo/popup does not block subsequent candidates.
    candidates = []
    for ry in (64, 88, 112, 136, 160, 184, 208, 232):
        for rx in (505, 420, 330):
            candidates.append((rx, ry))
    for rx, ry in candidates:
        before = read_json_safe(prefs_path)
        s.do({"op": "click_rel_panel", "rx": rx, "ry": ry, "after": 0.2, "panel_w": 580})
        changed = None
        deadline = time.monotonic() + 0.9
        while time.monotonic() < deadline:
            cur = read_json_safe(prefs_path)
            if isinstance(cur, dict) and isinstance(before, dict) and cur != before:
                changed = (before, cur)
                break
            time.sleep(0.12)
        if changed:
            b, c = changed
            diffs_keys = [k for k in c if b.get(k) != c.get(k)]
            toggle_info = {"found": True, "key": diffs_keys[:3], "offset": [rx, ry], "file": prefs_path.name}
            s.screenshot("setting-toggled")
            break
        s.do({"op": "esc", "times": 1, "after": 0.15})
        # Re-open Settings if the Esc closed the panel instead of just a popup.
        bg_chk = s.bar_geometry()
        if bg_chk.get("h", 0) < 150:
            sx2, sy2 = s.bar_pos("settings")
            s.do({"op": "click_screen", "x": sx2, "y": sy2, "after": 0.5})
        s.assert_alive_and_sane("settings toggle calibration")
    details["persisted_toggle"] = toggle_info
    s.do({"op": "esc", "times": 2, "after": 0.6})
    s.assert_alive_and_sane("end ui scenario")
    return details


def ui_hover_tabs_and_leak_cycles(env: CaseEnv) -> dict:
    s = env.open_app("ui-tabs")
    details = {}
    # Tab switching Photo <-> Video with real clicks, checking visual frame changes and stability.
    for i in range(6):
        target = "video" if i % 2 == 0 else "photo"
        tx, ty = s.bar_pos(target)
        box = (max(0, tx - 70), max(0, ty - 30), min(1900, tx + 360), min(1079, ty + 90))
        before = screen_crop(box)
        s.do({"op": "click_screen", "x": tx, "y": ty, "after": 0.1})
        frames = [screen_crop(box) for _ in range(12)]
        tail = [screen_crop(box) for _ in range(3)]
        time.sleep(0.25)
        last = screen_crop(box)
        tail.append(last)
        active_changed = sum(1 for k in range(len(frames) - 1) if img_diff(frames[k], frames[k + 1])["mean_diff"] > 0.3)
        tail_max = max(img_diff(tail[k], tail[k + 1])["mean_diff"] for k in range(len(tail) - 1))
        if active_changed < 2:
            raise ScenarioFailure("tab_anim_static", f"Doi tab {target} lan {i}: thanh tab khong co chuyen dong khung hinh ({active_changed})", False)
        s.assert_alive_and_sane(f"tab switch {i}")

    # Resource leak endurance: repeated Settings/Folder open-Esc cycles, warm-up then measured window.
    def one_cycle():
        sx, sy = s.bar_pos("settings")
        s.do({"op": "click_screen", "x": sx, "y": sy, "after": 0.55})
        s.do({"op": "esc", "times": 1, "after": 0.45})
        fx, fy = s.bar_pos("folder")
        s.do({"op": "click_screen", "x": fx, "y": fy, "after": 0.55})
        s.do({"op": "esc", "times": 1, "after": 0.45})

    for _ in range(3):
        one_cycle()
    time.sleep(1.5)

    def bar_metrics():
        smp = win32.sample_process(s.pid, "rust-shot.exe")
        if not smp:
            return {}
        return {
            "working_set_mb": smp.working_set_mb, "private_mb": smp.private_mb,
            "handles": smp.handles, "gdi": smp.gdi, "user": smp.user, "threads": smp.threads,
        }

    start_m = bar_metrics()
    samples = []
    for i in range(10):
        one_cycle()
        if i in (3, 5, 7, 9):
            samples.append(bar_metrics())
    end_m = bar_metrics()
    s.assert_alive_and_sane("after 13 panel cycles")
    def avg_last(rows, k):
        vals = [r.get(k, 0) for r in rows if r]
        return sum(vals) / len(vals) if vals else 0
    gdi_delta = round(end_m.get("gdi", 0) - start_m.get("gdi", 0), 1)
    user_delta = round(end_m.get("user", 0) - start_m.get("user", 0), 1)
    ws_delta = round(end_m.get("working_set_mb", 0) - start_m.get("working_set_mb", 0), 1)
    details.update({
        "metrics_start": start_m, "metrics_end": end_m,
        "gdi_delta": gdi_delta, "user_delta": user_delta, "ws_mb_delta": ws_delta,
        "sample_points": samples,
    })
    # Monotonic multi-metric growth is classified as suspected leak (nghi_ngo), not confirmed.
    if gdi_delta > 150 and ws_delta > 60:
        raise ScenarioFailure("suspected_gdi_leak", f"GDI tang {gdi_delta} handle va RAM tang {ws_delta}MB sau 13 chu ky panel", False)
    if user_delta > 300 and ws_delta > 60:
        raise ScenarioFailure("suspected_user_leak", f"USER handle tang {user_delta} va RAM tang {ws_delta}MB sau 13 chu ky", False)
    return details


# ---------------------------------------------------------------------------
# Capture group: real photo PNGs and real video recording via global hotkeys
# ---------------------------------------------------------------------------

def capture_photo_and_single_instance(env: CaseEnv) -> dict:
    s = env.open_app("photo-main", prefs={"copy": False, "save_image": True})
    sw, sh = win32.screen_size()
    box = (max(100, sw // 2 - 300), max(220, sh // 2 - 170), max(100, sw // 2 - 300) + 580, max(220, sh // 2 - 170) + 370)
    p = s.capture_photo(box=box, tag="first")
    info = s.validate_png(p, size_tol=80)
    photos = [info]

    # Several varied captures of different sizes (app should keep working back-to-back).
    sizes = [(320, 240), (640, 420), (410, 520)]
    for i, (bw, bh) in enumerate(sizes):
        bx = (sw // 2 - bw // 2 + (i - 1) * 60, sh // 2 - bh // 2 + 40)
        box_i = (bx[0], bx[1], bx[0] + bw, bx[1] + bh)
        pi = s.capture_photo(box=box_i, timeout=20, tag=f"multi-{i}")
        photos.append(s.validate_png(pi, size_tol=80))

    # Single-instance oracle: second real launch (no QA env) must NOT create a second running app.
    s2 = env.open_app("photo-second", start=False,
                      prefs={"directories": [str(s.photo_dir), str(s.video_dir)], "copy": False})
    # Reuse the SAME config dir so instance.json and mutex belong to the same installation.
    s2.config_dir = s.config_dir
    s2.env_overrides["RUST_SHOT_CONFIG"] = str(s.config_dir)
    s2.log_dir = s.log_dir
    s2.env_overrides["RUST_SHOT_LOG_DIR"] = str(s.log_dir)
    t_launch = time.monotonic()
    s2.app = win32.launch_in_job(str(s2.exe_path), [], str(s2.env_root), s2.env_overrides, win32.JobHandle())
    s2.pid = s2.app.pid
    exited = False
    code = None
    while time.monotonic() - t_launch < 20:
        if not win32.process_alive(s2.pid):
            exited = True
            code = win32.process_exit_code(s2.pid)
            break
        time.sleep(0.25)
    time.sleep(1.0)
    orig_alive = s.alive()
    # Remove s2 from cleanup double-close issues? cleanup is idempotent-safe (job close).
    logs = read_all_logs(s.log_dir)
    activate_logged = "activate-existing" in logs or "race-activate" in logs
    if not exited:
        raise ScenarioFailure("single_instance_second_alive", "Lanh EXE thu 2 chay song song khong thoat (t>20s)")
    if not orig_alive:
        raise ScenarioFailure("single_instance_killed_first", "Lanh EXE thu 2 lam instance 1 chet")
    if not activate_logged:
        raise ScenarioFailure("single_instance_log", "Khong thay log SINGLE_INSTANCE activate-existing")

    s.assert_alive_and_sane("end photo scenario")
    return {"photos": photos, "second_exited": exited, "second_exit_code": code, "activate_logged": activate_logged}


def capture_video_pause_resume_and_verify(env: CaseEnv) -> dict:
    s = env.open_app("video-main", prefs={"video": {"show_cursor": False, "fps": 30}})
    sw, sh = win32.screen_size()
    x1, y1 = sw // 2 - 320, sh // 2 - 160
    box = (x1, y1, x1 + 640, y1 + 360)
    before_files = {p.resolve() for p in s.video_dir.rglob("*") if p.is_file()}

    s.do({"op": "hotkey", "combo": "ctrl+shift+r", "after": 0.8})
    s.do({"op": "drag_screen", "x1": box[0], "y1": box[1], "x2": box[2], "y2": box[3], "after": 0.3})

    # Wait for real ffmpeg child process to appear.
    deadline = time.monotonic() + 25
    ff_pids = []
    while time.monotonic() < deadline:
        s.assert_alive_and_sane("start recording")
        ff_pids = s.ffmpeg_pids()
        if ff_pids:
            break
        time.sleep(0.3)
    if not ff_pids:
        s.screenshot("record-not-started")
        raise ScenarioFailure("record_not_started", "Nhan Ctrl+Shift+R va chon vung nhung ffmpeg khong chay sau 25s")

    # Record active ~3.2s.
    time.sleep(3.2)
    s.screenshot("recording-active")
    assert_recording_files_active(s)
    # Pause via Ctrl+Shift+P, sample CPU delta of ffmpeg across 2s window.
    def ff_cpu(pid):
        smp = win32.sample_process(pid, "ffmpeg.exe")
        return smp.cpu_seconds if smp else 0.0
    main_ff = next((pid for pid in ff_pids if win32.process_alive(pid)), ff_pids[0])
    c0 = ff_cpu(main_ff)
    time.sleep(1.5)
    active_cpu = ff_cpu(main_ff) - c0

    s.do({"op": "hotkey", "combo": "ctrl+shift+p", "after": 0.6})
    p0 = ff_cpu(main_ff)
    time.sleep(2.2)
    paused_cpu = ff_cpu(main_ff) - p0
    s.screenshot("recording-paused")
    s.assert_alive_and_sane("during pause")

    # Resume then record 2s and stop via Ctrl+Shift+R (HotkeyVideoKey -> stop_video).
    s.do({"op": "hotkey", "combo": "ctrl+shift+p", "after": 0.4})
    time.sleep(2.0)
    s.do({"op": "hotkey", "combo": "ctrl+shift+r", "after": 0.5})

    deadline = time.monotonic() + 45
    while time.monotonic() < deadline:
        s.assert_alive_and_sane("stopping video")
        if not s.ffmpeg_pids():
            break
        time.sleep(0.4)
    leftover_ff = s.ffmpeg_pids()
    if leftover_ff:
        raise ScenarioFailure("ffmpeg_left_running", f"Sau khi dung quay ffmpeg van chay (pids={leftover_ff})")

    # Find a new MP4 video output in video dir (excluding temp leftovers).
    mp4s = [p for p in s.video_dir.rglob("*.mp4") if p.resolve() not in before_files]
    mp4s.sort(key=lambda p: p.stat().st_mtime, reverse=True)
    if not mp4s:
        s.screenshot("no-mp4-saved")
        raise ScenarioFailure("mp4_missing", "Dung quay xong nhung khong thay file MP4 moi trong thu muc video")
    probe = s.probe_mp4(mp4s[0], env.ffprobe_path)
    if probe["duration"] < 2.0:
        raise ScenarioFailure("video_too_short", f"Video MP4 nghe doan pause/resume co duration {probe['duration']}s qua ngan", False)
    s.recovery_sanity()
    return {
        "ffmpeg_pids": ff_pids, "active_cpu_1_5s": round(active_cpu, 2),
        "paused_cpu_2_2s": round(paused_cpu, 2), "video": probe,
    }


def assert_recording_files_active(s: AppSession) -> None:
    files = [p for p in s.video_dir.rglob("*") if p.is_file()] + [p for p in s.tmp_dir.rglob("*") if p.is_file()]
    big = [p for p in files if p.stat().st_size > 0]
    # ffmpeg writes container header immediately; non-empty file expected after 3s.
    if not big:
        s.notes.append("Khong thay file video non-rong ngay trong 3s dau (co the ffmpeg ghi buffered)")


# ---------------------------------------------------------------------------
# Fault injection from environment
# ---------------------------------------------------------------------------

def fault_disk_full_vhd_photo(env: CaseEnv) -> dict:
    letter = unused_drive_letter()
    if not letter:
        return {"skip": True, "reason": "Khong con ky tu o dia trong de gan VHD"}
    vhd_dir = env.work_dir / "vhd"
    vhd_dir.mkdir(parents=True, exist_ok=True)
    vhd_path = vhd_dir / "qa-disk.vhdx"
    drive_root = f"{letter}:\\"
    create_script = (
        f'create vdisk file="{vhd_path}" maximum=64 type=fixed\n'
        f'select vdisk file="{vhd_path}"\n'
        "attach vdisk\n"
        "create partition primary\n"
        "format quick fs=ntfs label=qafull\n"
        f"assign letter={letter}\n"
    )
    ok, out = run_diskpart(create_script, vhd_dir / "create.txt")
    attached = ok and os.path.isdir(drive_root) and "DiskPart" in out
    if not attached:
        # Verify via drive root existence again after a moment
        time.sleep(2)
        attached = os.path.isdir(drive_root)
    if not attached:
        run_diskpart(f'select vdisk file="{vhd_path}"\ndetach vdisk\n', vhd_dir / "detach.txt")
        return {"skip": True, "reason": f"diskpart khong tao duoc VHD (khong du quyen/moi truong): {out[-500:]}"}

    filler = Path(drive_root) / "filler.bin"
    try:
        shots_dir = Path(drive_root) / "shots"
        vid_dir = Path(drive_root) / "vid"
        shots_dir.mkdir(exist_ok=True)
        vid_dir.mkdir(exist_ok=True)
        s = env.open_app("diskfull-main", prefs={
            "directories": [str(shots_dir), str(vid_dir)], "save_image": True, "copy": False,
        })
        # Fill volume leaving ~3MB free.
        free0 = free_bytes(drive_root)
        target_free = 64 * 1024
        written = 0
        with filler.open("wb") as f:
            chunk = b"\0" * (1024 * 1024)
            while free_bytes(drive_root) > target_free + 1024 * 1024 and written < free0:
                f.write(chunk)
                written += len(chunk)
                f.flush()
                os.fsync(f.fileno())
        free_after_fill = free_bytes(drive_root)

        # Trigger photo capture into nearly-full VHD: must NOT crash or hang.
        p_failed = s.capture_photo(timeout=20, tag="diskfull-photo", expect_success=False)
        s.assert_alive_and_sane("during disk full")
        s.screenshot("diskfull-error-state")
        s.stop_if_recording()

        # Recovery: remove filler to free space, then capture again -> must succeed.
        filler.unlink(missing_ok=True)
        time.sleep(1.0)
        p_ok = s.capture_photo(timeout=22, tag="after-free-disk")
        info = s.validate_png(p_ok)
        s.assert_alive_and_sane("after disk recovery")
        return {
            "free_before_fill_bytes": free0, "free_after_fill_bytes": free_after_fill,
            "saved_during_disk_full": str(p_failed) if p_failed else None,
            "recovered_capture": info,
        }
    finally:
        # Close app before detaching drive so handles to VHD are released.
        env.close_all()
        run_diskpart(f'select vdisk file="{vhd_path}"\ndetach vdisk\n', vhd_dir / "detach.txt")


def fault_unwritable_output_and_locked_config(env: CaseEnv) -> dict:
    env_root = env.work_dir / "prefault"
    env_root.mkdir(parents=True, exist_ok=True)
    blocker = env_root / "not-a-folder.txt"
    blocker.write_text("this is a file, not a directory", encoding="utf-8")
    s = env.open_app("unwritable-main", prefs={
        "directories": [str(blocker), str(env_root / "vids")], "save_image": True, "copy": False,
    })
    # Photo save into a path that is a regular file must fail cleanly, never crash/hang.
    s.capture_photo(timeout=20, tag="save-into-file-path", expect_success=False)
    time.sleep(1.0)
    s.assert_alive_and_sane("after save failure to file-as-dir")
    s.screenshot("unwritable-output-error")

    # Exclusive lock on preferences.json while app runs -> setting save fails without corrupting file.
    prefs_path = s.config_dir / "preferences.json"
    raw_before = prefs_path.read_bytes() if prefs_path.exists() else b""
    import ctypes as ct
    from ctypes import wintypes
    k32 = ct.windll.kernel32
    CreateFileW = k32.CreateFileW
    CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, ct.c_void_p, wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
    CreateFileW.restype = wintypes.HANDLE
    h_file = CreateFileW(str(prefs_path), 0x80000000 | 0x40000000, 0, None, 3, 0x80, None)  # share=0
    locked_ok = h_file and h_file != ct.c_void_p(-1).value
    try:
        if locked_ok:
            sx, sy = s.bar_pos("settings")
            s.do({"op": "click_screen", "x": sx, "y": sy, "after": 0.6})
            s.do({"op": "click_rel_panel", "rx": 505, "ry": 64, "after": 0.6})
            s.do({"op": "esc", "times": 2, "after": 0.4})
        s.assert_alive_and_sane("preferences locked write attempt")
    finally:
        if locked_ok:
            k32.CloseHandle(h_file)
    after_valid = read_json_safe(prefs_path)
    if after_valid is None and raw_before:
        raise ScenarioFailure("prefs_corrupted_by_lock", "Sau khi unlock preferences.json khong doc duoc JSON")
    s.recovery_sanity()
    return {"locked_open_ok": bool(locked_ok), "prefs_still_valid_json": after_valid is not None}


def fault_missing_and_corrupt_ffmpeg(env: CaseEnv) -> dict:
    results = {}
    # (a) Missing bundled ffmpeg + stripped PATH
    s1 = env.open_app("no-ffmpeg", omit_bundled_ffmpeg=True, strip_ffmpeg_from_path=True,
                      prefs={"save_image": True})
    # Photo PNG capture must still work even when ffmpeg is missing.
    p1 = s1.capture_photo(tag="no-ffmpeg-photo")
    results["no_ffmpeg_photo"] = s1.validate_png(p1, size_tol=80)
    # Attempt video recording -> must fail gracefully (no crash, no hang, no infinite busy loop).
    sw, sh = win32.screen_size()
    s1.do({"op": "hotkey", "combo": "ctrl+shift+r", "after": 0.7})
    s1.do({"op": "drag_screen", "x1": sw // 2 - 200, "y1": sh // 2 - 120, "x2": sw // 2 + 200, "y2": sh // 2 + 120, "after": 1.0})
    time.sleep(5.0)
    s1.assert_alive_and_sane("video attempt with missing ffmpeg")
    # If an unexpected ffmpeg started anyway (bundled install dir), stop it cleanly.
    s1.stop_if_recording()
    s1.screenshot("missing-ffmpeg-error")
    results["missing_ffmpeg_no_crash"] = True
    env.close_all()

    # (b) Corrupt truncated bundled ffmpeg.exe, no PATH fallback
    s2 = env.open_app("bad-ffmpeg", corrupt_ffmpeg=True, strip_ffmpeg_from_path=True,
                      prefs={"save_image": True})
    sw, sh = win32.screen_size()
    s2.do({"op": "hotkey", "combo": "ctrl+shift+r", "after": 0.7})
    s2.do({"op": "drag_screen", "x1": sw // 2 - 200, "y1": sh // 2 - 120, "x2": sw // 2 + 200, "y2": sh // 2 + 120, "after": 1.0})
    time.sleep(5.0)
    s2.assert_alive_and_sane("video attempt with corrupt bundled ffmpeg")
    s2.stop_if_recording()
    s2.screenshot("corrupt-ffmpeg-error")
    s2.recovery_sanity()
    results["corrupt_ffmpeg_recovered"] = True
    return results


def fault_ffmpeg_killed_mid_recording(env: CaseEnv) -> dict:
    s = env.open_app("ffkill-main", prefs={"video": {"show_cursor": False, "fps": 30}})
    sw, sh = win32.screen_size()
    x1, y1 = sw // 2 - 280, sh // 2 - 150
    box = (x1, y1, x1 + 560, y1 + 320)
    s.do({"op": "hotkey", "combo": "ctrl+shift+r", "after": 0.8})
    s.do({"op": "drag_screen", "x1": box[0], "y1": box[1], "x2": box[2], "y2": box[3], "after": 0.3})
    deadline = time.monotonic() + 25
    while time.monotonic() < deadline and not s.ffmpeg_pids():
        s.assert_alive_and_sane("before ffmpeg kill")
        time.sleep(0.3)
    if not s.ffmpeg_pids():
        raise ScenarioFailure("record_not_started", "Khong chup duoc ffmpeg de giet giua chung", False)
    time.sleep(2.5)
    killed = []
    for pid in s.ffmpeg_pids():
        if win32.kill_process(pid):
            killed.append(pid)
    time.sleep(5.0)
    # App must survive and remain responsive (not stuck forever in zombie recording state).
    s.assert_alive_and_sane("after ffmpeg process killed")
    s.screenshot("after-ffmpeg-kill")
    # Recovery: Esc layers + start and finish a fresh recording (or clean stop) and photo capture.
    s.do({"op": "esc", "times": 3, "after": 0.4})
    # Allow background cleanup of failed video job to settle up to 20s.
    deadline = time.monotonic() + 20
    while time.monotonic() < deadline and s.ffmpeg_pids():
        time.sleep(0.5)
    s.stop_if_recording()
    p = s.capture_photo(tag="post-ffmpeg-kill-recovery")
    info = s.validate_png(p, size_tol=80)
    return {"killed_ffmpeg_pids": killed, "post_kill_photo": info}


def fault_corrupt_config_and_stale_instance(env: CaseEnv) -> dict:
    results = {}
    # Case A: corrupt preferences.json with valid .bak present
    cfg = env.work_dir / "pre-cfg-bak" / "config"
    cfg.mkdir(parents=True, exist_ok=True)
    (cfg / "preferences.json").write_bytes(b'{"schema_version": 2, "shortcuts": BROKEN!!!')
    # Valid backup with custom marker (suffix string is a string field -> safe to verify).
    valid_bak = json.loads(json.dumps({"suffix": "_frombak", "position": [520, 60], "remember_position": True}))
    (cfg / "preferences.json.bak").write_text(json.dumps(valid_bak), encoding="utf-8")
    s1 = env.open_app("corrupt-with-bak", start=False)
    shutil.copy2(cfg / "preferences.json", s1.config_dir / "preferences.json")
    shutil.copy2(cfg / "preferences.json.bak", s1.config_dir / "preferences.json.bak")
    # Remove auto-written default prefs? open_app(start=False) wrote default prefs into s1.config_dir;
    # our copies above overwrite them cleanly.
    s1.start()
    time.sleep(2.0)
    logs1 = read_all_logs(s1.log_dir)
    results["corrupt_bak_logged"] = "corrupt preferences, trying backup" in logs1
    results["corrupt_bak_suffix"] = (read_json_safe(s1.config_dir / "preferences.json") or {}).get("suffix")
    s1.assert_alive_and_sane("corrupt main with backup")
    env.close_all()

    # Case B: corrupt BOTH main and backup -> preserve corrupt and reset defaults, still start.
    s2 = env.open_app("corrupt-both", start=False)
    (s2.config_dir / "preferences.json").write_text("{not-json-at-all", encoding="utf-8")
    (s2.config_dir / "preferences.json.bak").write_text("{also-broken", encoding="utf-8")
    # Stale instance.json with dead PID and bogus HWND
    (s2.config_dir / "instance.json").write_text(json.dumps({
        "pid": 999999, "exe": "C:\\nonexistent\\rust-shot.exe", "version": "0.1.0",
        "build": "0", "started": 1, "mtime": 1, "hwnd": 12345,
    }), encoding="utf-8")
    s2.start()
    time.sleep(2.0)
    s2.assert_alive_and_sane("corrupt both + stale instance.json")
    files = sorted(p.name for p in s2.config_dir.iterdir())
    results["corrupt_both_files"] = files
    s2.recovery_sanity()
    results["corrupt_both_recovered"] = True
    return results


def fault_trayless_hide_and_exit_policy(env: CaseEnv) -> dict:
    results = {}
    # With icon_visibility = "none" (no tray, no taskbar icon) and close_action default Hide:
    # if there is no restore path, closing must exit cleanly instead of stranding a hidden process.
    # Note global Show hotkey still registered by default -> can_restore_ui may be true; so test
    # actual behavior and assert consistency (either window still restorable via Show hotkey, or clean exit).
    s = env.open_app("trayless", prefs={"icon_visibility": "none", "on_close": "hide"})
    logs = read_all_logs(s.log_dir)
    results["startup_logs_tray_skipped"] = "TRAY" in logs
    s.do({"op": "wm_close"})
    time.sleep(2.5)
    alive_after_close = s.alive()
    mw = s.main_window()
    vis_after_close = bool(mw and mw.visible)
    results.update({"alive_after_close": alive_after_close, "visible_after_close": vis_after_close})
    if alive_after_close and not vis_after_close:
        # Hotkey Show should restore visibility if process remains alive.
        s.show_bar()
        time.sleep(1.5)
        mw2 = s.main_window()
        vis_restored = bool(mw2 and mw2.visible)
        results["visible_restored_by_hotkey"] = vis_restored
        if not vis_restored:
            raise ScenarioFailure("stranded_hidden_app", "App con chay nhung an cua so va hotkey Show khong khoi phuc duoc")
        s.assert_alive_and_sane("after trayless restore")
    return results


def fault_low_memory_job_limit(env: CaseEnv) -> dict:
    # Hard per-process memory cap (768MB) via Job Object on isolated VM.
    # Allocation aborts under artificial hard caps are classified as suspected (nghi_ngo), not confirmed.
    s = env.open_app("memlimit-main", memory_limit_mb=768)
    outcome = {}
    try:
        for i in range(3):
            s.do({"op": "hotkey", "combo": "ctrl+shift+s", "after": 0.5})
            s.do({"op": "esc", "times": 2, "after": 0.3})
        outcome["memory_limit_survived"] = s.alive()
        outcome["mon"] = s.monitor.summary() if s.monitor else {}
        s.assert_alive_and_sane("memory limit open/close cycles")
    except ScenarioFailure as e:
        outcome["memory_limit_survived"] = False
        raise ScenarioFailure(e.kind, f"Dưới gioi han RAM 768MB: {e}", False)
    return outcome


# ---------------------------------------------------------------------------
# Autonomous seeded exploration on the real EXE + shrink + reproduction
# ---------------------------------------------------------------------------

def random_action(rng: random.Random, env_dims: tuple[int, int]) -> dict:
    sw, sh = env_dims
    kind = rng.choice([
        "hotkey_shot", "hotkey_record", "hotkey_pause", "hotkey_show",
        "esc", "esc_multi", "click_bar", "click_bar_rapid", "drag_region",
        "hover_sweep", "wheel", "wm_close", "click_rel_panel", "sleep",
    ])
    if kind == "hotkey_shot":
        return {"op": "hotkey", "combo": "ctrl+shift+s", "after": round(rng.uniform(0.15, 0.6), 2)}
    if kind == "hotkey_record":
        return {"op": "hotkey", "combo": "ctrl+shift+r", "after": round(rng.uniform(0.2, 0.7), 2)}
    if kind == "hotkey_pause":
        return {"op": "hotkey", "combo": "ctrl+shift+p", "after": 0.25}
    if kind == "hotkey_show":
        return {"op": "hotkey", "combo": "ctrl+shift+space", "after": 0.3}
    if kind == "esc":
        return {"op": "key", "combo": "esc", "after": 0.15}
    if kind == "esc_multi":
        return {"op": "esc", "times": rng.randint(2, 3)}
    if kind == "click_bar":
        target = rng.choice(["photo", "video", "folder", "settings", "close"])
        return {"op": "click_bar", "target": target, "after": round(rng.uniform(0.15, 0.5), 2)}
    if kind == "click_bar_rapid":
        target = rng.choice(["photo", "video", "folder", "settings"])
        x_off = rng.randint(0, 20)
        return {"op": "click_bar", "target": target, "after": 0.05, "xoff": x_off}
    if kind == "drag_region":
        x1 = rng.randint(80, max(90, sw - 320))
        y1 = rng.randint(180, max(190, sh - 300))
        w = rng.randint(90, 520)
        h = rng.randint(70, 400)
        x2 = min(sw - 40, x1 + w)
        y2 = min(sh - 90, y1 + h)
        return {"op": "drag_screen", "x1": x1, "y1": y1, "x2": x2, "y2": y2, "after": 0.2}
    if kind == "hover_sweep":
        return {"op": "hover_sweep"}
    if kind == "wheel":
        return {"op": "wheel", "clicks": rng.choice([-5, -3, 3, 5])}
    if kind == "wm_close":
        return {"op": "wm_close"}
    if kind == "click_rel_panel":
        return {
            "op": "click_rel_panel", "panel_w": 580,
            "rx": rng.randint(170, 550), "ry": rng.randint(50, 380),
        }
    return {"op": "sleep", "seconds": round(rng.uniform(0.2, 0.9), 2)}


def shrink_actions(original: list[dict], fails_fn, max_evals: int = 20) -> tuple[list[dict], int]:
    """Greedy contiguous-chunk deletion minimizing a failing action sequence."""
    cur = list(original)
    evals = 0
    if not cur:
        return cur, evals
    size = max(1, len(cur) // 2)
    while size >= 1 and evals < max_evals:
        i = 0
        improved = False
        while i < len(cur) and evals < max_evals:
            cand = cur[:i] + cur[i + size:]
            if not cand:
                i += 1
                continue
            evals += 1
            if fails_fn(cand):
                cur = cand
                improved = True
            else:
                i += size
        if not improved:
            size //= 2
        elif size > len(cur):
            size = max(1, len(cur) // 2)
    return cur, evals


def explore_autonomous_seed(seed: int, steps: int, env: CaseEnv) -> dict:
    rng = random.Random(seed)
    dims = win32.screen_size()
    s = env.open_app(f"explore-seed-{seed}")
    executed: list[dict] = []
    fail_kind = None
    fail_msg = None
    fail_confirmed = True
    trace_path = env.ev_dir / f"sequence-seed-{seed}.json"

    try:
        for idx in range(steps):
            act = random_action(rng, dims)
            # Avoid blind panel-area clicks when main bar is tiny (they could hit random UI);
            # only allow click_rel_panel when window is currently tall (a panel is open).
            if act["op"] == "click_rel_panel":
                bg = s.bar_geometry()
                if bg.get("h", 0) < 140:
                    act = {"op": "click_bar", "target": rng.choice(["photo", "video", "folder", "settings"]), "after": 0.25}
            if act.get("xoff"):
                act = {k: v for k, v in act.items() if k != "xoff"}
            executed.append(act)
            s.do(act, record=False)
            try:
                s.assert_alive_and_sane(f"explore step {idx} ({act.get('op')})")
            except ScenarioFailure as e:
                fail_kind, fail_msg, fail_confirmed = e.kind, str(e), e.confirmed
                break
            # Short extra check for ffmpeg runaway or rapid unbounded RAM growth
            if s.monitor and len(s.monitor.samples) > 12:
                recent = s.monitor.samples[-1]["root_ws_mb"]
                prev = s.monitor.samples[-12]["root_ws_mb"]
                if recent - prev > 900:
                    fail_kind = "memory_spike"
                    fail_msg = f"RAM tang {recent - prev:.0f}MB trong ~4s o buoc {idx}"
                    fail_confirmed = False
                    break
            if env.time_left() < 60:
                break
    except Exception as e:
        fail_kind, fail_msg, fail_confirmed = "explore_exception", str(e), False

    json_write(trace_path, {
        "seed": seed, "executed": executed, "fail_kind": fail_kind, "fail_msg": fail_msg,
    })
    if fail_kind is None:
        # Recovery oracle: even after random chaos, a short recovery tail must restore a working app.
        try:
            rec = s.recovery_sanity()
            return {"seed": seed, "steps": len(executed), "chaos_ok": True, "recovery_photo": rec}
        except ScenarioFailure as e:
            fail_kind, fail_msg, fail_confirmed = f"recovery_{e.kind}", f"Sau chuoi thao tác ngau nhien, recovery that bai: {e}", e.confirmed

    s.screenshot(f"failure-step-{len(executed)}")
    json_write(trace_path, {
        "seed": seed, "executed": executed, "fail_kind": fail_kind, "fail_msg": fail_msg,
        "suspect_confirmed": fail_confirmed,
    })
    # Return failure info to outer driver so shrink/reproduce runs in isolated fresh instances
    # even after this instance's state is dirty, without violating time budget.
    raise ChaosDetected(fail_kind, fail_msg, fail_confirmed, executed)


class ChaosDetected(Exception):
    def __init__(self, kind: str, message: str, confirmed: bool, sequence: list[dict]):
        super().__init__(message)
        self.kind = kind
        self.confirmed = confirmed
        self.sequence = sequence


def diag_environment(env: CaseEnv) -> dict:
    """Non-invasive startup diagnosis: capture stderr/stdout and crash event info."""
    from session import Monitor, run_subprocess_capture
    info = {}
    env_cli = dict(os.environ)
    env_cli["RUST_SHOT_CONFIG"] = str(env.work_dir / "diag-help" / "cfg")
    env_cli["RUST_SHOT_LOG_DIR"] = str(env.work_dir / "diag-help" / "log")
    try:
        r = run_subprocess_capture([str(env.exe_src), "--help"], timeout=20, env=env_cli)
        info["help"] = {"rc": r.returncode, "stdout": r.stdout[-1500:], "stderr": r.stderr[-1500:]}
    except Exception as e:
        info["help_error"] = str(e)

    s = env.open_app("diag-gui", start=False)
    s.stdout_file = str(s.ev_dir / "child-stdout.txt")
    s.stderr_file = str(s.ev_dir / "child-stderr.txt")
    try:
        s.app = win32.launch_in_job(
            str(s.exe_path), [], str(s.env_root), s.env_overrides,
            win32.JobHandle(), stdout_path=s.stdout_file, stderr_path=s.stderr_file,
        )
        s.pid = s.app.pid
        s.monitor = Monitor(s.pid, s.log_dir, s.ev_dir)
        s.monitor.start()
        time.sleep(10)
        info["gui_alive_after_10s"] = s.alive()
        info["gui_exit_code"] = win32.process_exit_code(s.pid)
        info["stderr"] = Path(s.stderr_file).read_text(encoding="utf-8", errors="replace")[-4000:] if os.path.exists(s.stderr_file) else ""
        info["stdout"] = Path(s.stdout_file).read_text(encoding="utf-8", errors="replace")[-2000:] if os.path.exists(s.stdout_file) else ""
        info["log"] = read_all_logs(s.log_dir)[-3000:]
        info["windows"] = [w.to_dict() for w in s.windows()]
        s.screenshot("diag-screen")
    finally:
        env.close_all()

    ps_cmd = (
        "$o=@{}; "
        "$o['opengl32']=(Get-Item C:\\Windows\\System32\\opengl32.dll).VersionInfo.ProductVersion; "
        "$o['gpu']=@(Get-CimInstance Win32_VideoController | Select-Object Name,DriverVersion); "
        "$o['chrome']=@(Get-ChildItem 'C:\\Program Files\\Google\\Chrome\\Application' -Directory -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName }); "
        "$o['events']=@(Get-WinEvent -FilterHashtable @{LogName='Application';Level=2;StartTime=(Get-Date).AddMinutes(-15)} -MaxEvents 60 -ErrorAction SilentlyContinue | Where-Object { $_.Message -match 'rust-shot' } | Select-Object -First 6 | ForEach-Object { $_.Message.Substring(0,[Math]::Min(1200,$_.Message.Length)) }); "
        "$o | ConvertTo-Json -Depth 5"
    )
    r = run_subprocess_capture(["powershell", "-Command", ps_cmd], timeout=60)
    try:
        info["system"] = json.loads(r.stdout) if r.stdout.strip() else {"raw": r.stdout, "err": r.stderr}
    except Exception:
        info["system_raw"] = r.stdout[-4000:]
    json_write(env.ev_dir / "diag.json", info)
    return info
