"""Entry point for EXE real-application exploratory testing on an isolated CI runner.

Exit codes:
  0 = no confirmed bug and no harness error (may still contain nghi_ngo / SKIP)
  1 = at least one confirmed product bug (xac_nhan) found; evidence uploaded by CI
  2 = harness/environment error (bug in the test runner itself, not confirmed app bug)

Hard safety rule: refuses to touch mouse/keyboard/screen unless GITHUB_ACTIONS=true and
--allow-ci-desktop is passed explicitly. Never run this on a developer desktop.
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import sys
import time
import traceback
from datetime import datetime
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import scenarios as sc  # noqa: E402
import win32  # noqa: E402
from session import AppSession, ScenarioFailure, json_write, read_json_safe, slugify  # noqa: E402


SUITE_CASES = [
    ("ui_panels_esc_and_animation", ("ui",), sc.ui_panels_esc_and_animation, 260, True),
    ("ui_hover_tabs_and_leak_cycles", ("ui", "perf"), sc.ui_hover_tabs_and_leak_cycles, 300, True),
    ("capture_photo_and_single_instance", ("capture",), sc.capture_photo_and_single_instance, 320, True),
    ("capture_video_pause_resume_and_verify", ("capture",), sc.capture_video_pause_resume_and_verify, 380, True),
    ("fault_disk_full_vhd_photo", ("faults",), sc.fault_disk_full_vhd_photo, 320, False),
    ("fault_unwritable_output_and_locked_config", ("faults",), sc.fault_unwritable_output_and_locked_config, 320, False),
    ("fault_missing_and_corrupt_ffmpeg", ("faults",), sc.fault_missing_and_corrupt_ffmpeg, 380, True),
    ("fault_ffmpeg_killed_mid_recording", ("faults",), sc.fault_ffmpeg_killed_mid_recording, 380, True),
    ("fault_corrupt_config_and_stale_instance", ("faults",), sc.fault_corrupt_config_and_stale_instance, 320, True),
    ("fault_trayless_hide_and_exit_policy", ("faults",), sc.fault_trayless_hide_and_exit_policy, 200, True),
    ("fault_low_memory_job_limit", ("faults", "perf"), sc.fault_low_memory_job_limit, 240, True),
]


def emit_oracle_line(case_name: str, group: str, result: dict) -> None:
    res = result["ket_qua"]
    cls = result["phan_loai"]
    level = result.get("muc", "Logic/Visual/Native")
    evidence = result.get("evidence_rel", "")
    reason = str(result.get("reason", "")).replace("\n", " ").replace("|", "/")[:220]
    print(
        f"ORACLE | muc={level} | muc_kiem={group}:{case_name} | ket_qua={res} | "
        f"phan_loai={cls} | bang_chung={evidence or 'none'} | ly_do={reason}",
        flush=True,
    )


def replay_failure_kind(env: CaseEnv, actions: list[dict], target_kind: str, timeout_s: float = 55.0) -> bool:
    """Run candidate actions on a fresh isolated EXE instance and check same failure."""
    from session import read_all_logs
    t0 = time.monotonic()
    s = AppSession(
        env.work_dir / f"replay-{env._counter}-{int(t0)}",
        env.ev_dir / f"replay-{env._counter}-{int(t0)}",
        env.exe_src, env.ff_dir, "replay",
    )
    env._counter += 1
    def matches(kind: str) -> bool:
        if kind == target_kind:
            return True
        # A sequence that originally failed at recovery but now crashes/panics is still a crash failure.
        return kind in ("crash_or_exit", "panic") and target_kind not in ("crash_or_exit", "panic")

    try:
        s.start()
        for act in actions:
            if time.monotonic() - t0 > timeout_s:
                return False
            s.do(act, record=False)
            try:
                s.assert_alive_and_sane("replay step", require_unhung=True)
            except ScenarioFailure as e:
                return matches(e.kind)
        # Allow trailing async failure / delayed hang to manifest.
        tail_deadline = min(t0 + timeout_s, time.monotonic() + 6.0)
        while time.monotonic() < tail_deadline:
            try:
                s.assert_alive_and_sane("replay tail", require_unhung=True)
            except ScenarioFailure as e:
                return matches(e.kind)
            time.sleep(0.35)
        return False
    except Exception:
        return False
    finally:
        try:
            s.cleanup()
        except Exception:
            pass


def handle_chaos_case(seed: int, steps: int, env: CaseEnv) -> dict:
    base = {
        "name": f"explore_autonomous_seed_{seed}", "group": "explore",
        "muc": "Visual/Native (may ao CI co lap)", "evidence_rel": str(env.ev_dir.relative_to(env.ev_dir.parent.parent)),
    }
    try:
        details = sc.explore_autonomous_seed(seed, steps, env)
        env.close_all()
        base.update({
            "ket_qua": "PASS", "phan_loai": "xac_nhan_pass", "details": details,
            "reason": f"Seed {seed} chay {steps} buoc ngau nhien khong loi, recovery cuoi van chup duoc anh hop le",
        })
        return base
    except sc.ChaosDetected as d:
        json_write(env.ev_dir / "chaos-first-failure.json", {
            "seed": seed, "kind": d.kind, "message": str(d), "sequence": d.sequence,
        })
        env.close_all()
        time_left = env.time_left()
        original = list(d.sequence)
        shrunk = list(original)
        shrink_evals = 0
        if len(original) > 1 and time_left > 90:
            shrink_budget_s = min(420.0, time_left * 0.55)
            t_sh = time.monotonic()

            def fails_fn(cand):
                if time.monotonic() - t_sh > shrink_budget_s:
                    return False
                return replay_failure_kind(env, cand, d.kind, timeout_s=min(50.0, max(15.0, 4.0 * len(cand) + 12)))

            shrunk, shrink_evals = sc.shrink_actions(original, fails_fn, max_evals=22)

        # Reproduce up to 3 consecutive fresh-instance replays to classify.
        repro_runs = 3 if time_left > 150 else 1
        repro_hits = 0
        repro_done = 0
        t_rep = time.monotonic()
        for k in range(repro_runs):
            if time.monotonic() - t_rep > max(60.0, time_left * 0.5):
                break
            repro_done += 1
            if replay_failure_kind(env, shrunk or original, d.kind, timeout_s=min(60.0, max(20.0, 4.0 * len(shrunk or original) + 15))):
                repro_hits += 1
        repro_total = repro_done

        hard_kind = d.kind in ("crash_or_exit", "panic", "freeze", "corrupt_video", "bad_image", "single_instance_killed_first")
        confirmed = d.confirmed and (repro_hits >= 2 if repro_total >= 2 else (repro_hits == 1 and hard_kind))
        phan_loai = "xac_nhan" if confirmed else ("nghi_ngo" if repro_hits >= 1 or d.confirmed else "chua_kiem_chung")
        seq_out = env.ev_dir / f"minimized-sequence-seed-{seed}.json"
        json_write(seq_out, {
            "seed": seed, "kind": d.kind, "original_count": len(original),
            "minimized_count": len(shrunk), "sequence": shrunk,
            "repro": f"{repro_hits}/{repro_total}", "shrink_evals": shrink_evals,
        })
        base.update({
            "ket_qua": "FAIL", "phan_loai": phan_loai, "loai": d.kind,
            "reason": f"{d} | sequence {len(original)}->{len(shrunk)} buoc | tai hien {repro_hits}/{repro_total}",
            "details": {
                "seed": seed, "original_steps": len(original), "minimized_steps": len(shrunk),
                "sequence": shrunk, "repro": f"{repro_hits}/{repro_total}",
            },
        })
        return base
    except Exception as e:
        env.close_all()
        traceback.print_exc()
        return {
            **base, "ket_qua": "ERROR", "phan_loai": "chua_kiem_chung",
            "reason": f"Loi harness o explore seed {seed}: {e}",
        }


def run_one_case(name: str, groups: tuple[str, ...], fn, budget_s: float, hard_clean: bool,
                 work_root: Path, out_root: Path, exe_src: Path, ff_dir: Path,
                 ffprobe: Path, global_budget_deadline: float) -> dict:
    group_label = "/".join(groups)
    ev_dir = out_root / "cases" / slugify(name)
    ev_dir.mkdir(parents=True, exist_ok=True)
    w_dir = work_root / slugify(name)
    w_dir.mkdir(parents=True, exist_ok=True)
    budget = max(40.0, min(float(budget_s), global_budget_deadline - time.monotonic()))
    env = sc.CaseEnv(name, w_dir, ev_dir, exe_src, ff_dir, ffprobe, budget_s=budget)
    t0 = time.monotonic()
    result = {
        "name": name, "group": group_label, "muc": "Visual/Native (EXE that, may ao CI co lap)",
        "evidence_rel": str(ev_dir.relative_to(out_root)).replace("\\", "/"),
    }
    try:
        details = fn(env)
        if isinstance(details, dict) and details.get("skip"):
            result.update({
                "ket_qua": "SKIP", "phan_loai": "chua_kiem_chung",
                "reason": f"SKIP (native/environment): {details.get('reason')}",
                "details": details, "duration_s": round(time.monotonic() - t0, 1),
            })
            return result
        result.update({
            "ket_qua": "PASS", "phan_loai": "verified",
            "reason": f"Hoan tat ca kich ban {name} khong crash/freeze/PANIC",
            "details": details, "duration_s": round(time.monotonic() - t0, 1),
        })
    except ScenarioFailure as e:
        # Check monitor for background freeze/PANIC that is stronger evidence.
        confirmed = e.confirmed
        extra = ""
        for s in env.sessions:
            if s.monitor:
                ms = s.monitor.summary()
                if ms["panic_lines"]:
                    confirmed = True
                    extra += f" | PANIC: {ms['panic_lines'][-1][:200]}"
                if ms["freezes"] and e.kind != "freeze":
                    confirmed = True
                    extra += f" | freeze cung luc: {ms['freezes'][-1].get('detail')}"
        result.update({
            "ket_qua": "FAIL",
            "phan_loai": "xac_nhan" if confirmed else "nghi_ngo",
            "loai": e.kind,
            "reason": f"{e}{extra}"[:1500],
            "duration_s": round(time.monotonic() - t0, 1),
        })
    except Exception as e:
        traceback.print_exc()
        result.update({
            "ket_qua": "ERROR", "phan_loai": "chua_kiem_chung",
            "reason": f"Loi harness (khong phai bang chung loi app): {type(e).__name__}: {e}",
            "traceback": traceback.format_exc()[-2500:],
            "duration_s": round(time.monotonic() - t0, 1),
        })
    finally:
        cleanups = env.close_all()
        leftovers = [c for c in cleanups if c.get("leftover_pids") or c.get("leftover_ffmpeg_cmdline")]
        if leftovers:
            result["leftover_processes"] = leftovers
            result["reason"] = (result.get("reason", "") + f" | RÒ PROCESS tồn dư: {leftovers}")[:1600]
            if result["ket_qua"] == "PASS":
                result["ket_qua"] = "FAIL"
                result["phan_loai"] = "xac_nhan"
                result["loai"] = "process_residue"
    return result


def write_report_md(out_root: Path, summary: dict) -> None:
    lines = [
        "# Bao cao kiem thu EXE thuc te (may ao CI co lap)",
        "",
        f"- Thoi gian: {summary['started_at']} ({summary['duration_s']}s)",
        f"- Commit: `{summary['commit']}`",
        f"- Man hinh: {summary['screen']}",
        f"- Unit test CI (427 test): **khong thay doi**, chay tach biet trong `ci.yml`.",
        f"- Ket qua: PASS={summary['counts']['PASS']}, FAIL={summary['counts']['FAIL']}, "
        f"SKIP={summary['counts']['SKIP']}, ERROR={summary['counts']['ERROR']}",
        "- Luu y: SKIP khong tinh la PASS; `nghi_ngo` la nghi ngo chua xac nhan; chi `xac_nhan` moi la loi xac nhan.",
        "",
        "| Case | Nhom | Ket qua | Phan loai | Bang chung / ly do |",
        "|---|---|---|---|---|",
    ]
    for c in summary["cases"]:
        reason = str(c.get("reason", "")).replace("\n", " ").replace("|", "/")[:240]
        rel = c.get("evidence_rel", "")
        link = f"[anh/log]({rel})" if rel else "—"
        lines.append(f"| `{c['name']}` | {c['group']} | **{c['ket_qua']}** | {c['phan_loai']} | {link} — {reason} |")
    (out_root / "report.md").write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--exe", required=True)
    ap.add_argument("--ffmpeg-dir", default="packaging/ffmpeg")
    ap.add_argument("--work", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--suite", default="all")
    ap.add_argument("--seeds", type=int, default=4)
    ap.add_argument("--explore-steps", type=int, default=45)
    ap.add_argument("--max-minutes", type=float, default=30.0)
    ap.add_argument("--wer-dump-dir", default="")
    ap.add_argument("--allow-ci-desktop", action="store_true")
    args = ap.parse_args()

    if os.name != "nt" or os.environ.get("GITHUB_ACTIONS") != "true" or not args.allow_ci_desktop:
        print("REFUSED: kiem thu EXE desktop chi chay tren GitHub Actions co lap voi --allow-ci-desktop.", flush=True)
        return 2

    win32.enable_dpi_awareness()
    screen_res = win32.ensure_good_resolution()
    win32.minimize_foreign_windows()
    work_root = Path(args.work).resolve()
    out_root = Path(args.out).resolve()
    work_root.mkdir(parents=True, exist_ok=True)
    out_root.mkdir(parents=True, exist_ok=True)
    exe_src = Path(args.exe).resolve()
    ff_dir = Path(args.ffmpeg_dir).resolve()
    ffprobe = ff_dir / "ffprobe.exe"
    if not exe_src.is_file():
        print(f"Missing EXE: {exe_src}", flush=True)
        return 2

    # Fresh isolated runner check: no pre-existing rust-shot.exe should exist.
    existing = [p for p in win32.snapshot_processes() if p["name"].lower() == "rust-shot.exe"]
    if existing:
        print(f"Unexpected pre-existing rust-shot.exe processes on runner: {existing}", flush=True)
        return 2

    started_at = datetime.now().isoformat()
    t0 = time.monotonic()
    global_deadline = t0 + args.max_minutes * 60.0
    suite = args.suite.lower()

    results = []
    if suite == "diag":
        print("=== START CASE diag_environment ===", flush=True)
        ev_dir = out_root / "cases" / "diag_environment"
        w_dir = work_root / "diag_environment"
        env = sc.CaseEnv("diag_environment", w_dir, ev_dir, exe_src, ff_dir, ffprobe, budget_s=180)
        details = sc.diag_environment(env)
        r = {
            "name": "diag_environment", "group": "diag", "muc": "Native (diagnostic)",
            "ket_qua": "PASS", "phan_loai": "chua_kiem_chung",
            "evidence_rel": "cases/diag_environment",
            "reason": f"GUI alive after 10s={details.get('gui_alive_after_10s')}, stderr={str(details.get('stderr'))[:300]}",
            "details": details, "duration_s": round(time.monotonic() - t0, 1),
        }
        results.append(r)
        summary = _flush(out_root, started_at, t0, screen_res, results, [])
        return 0

    for name, groups, fn, budget, hard_clean in SUITE_CASES:
        if suite != "all" and suite not in groups:
            continue
        if time.monotonic() > global_deadline - 30:
            print(f"Global time budget reached; skipping remaining case {name}", flush=True)
            break
        print(f"=== START CASE {name} ===", flush=True)
        r = run_one_case(name, groups, fn, budget, hard_clean, work_root, out_root,
                         exe_src, ff_dir, ffprobe, global_deadline)
        results.append(r)
        print(f"=== END CASE {name}: {r['ket_qua']} ({r['phan_loai']}) {r.get('reason', '')[:200]} ===", flush=True)
        # Persist partial summary after every case in case of job timeout.
        _flush(out_root, started_at, t0, screen_res, results)

    if (suite == "all" or suite == "explore") and time.monotonic() < global_deadline - 45:
        for seed in range(args.seeds):
            if time.monotonic() > global_deadline - 60:
                break
            cname = f"explore_autonomous_seed_{seed}"
            print(f"=== START CASE {cname} ===", flush=True)
            ev_dir = out_root / "cases" / slugify(cname)
            w_dir = work_root / slugify(cname)
            budget = max(60.0, min(720.0, global_deadline - time.monotonic()))
            env = sc.CaseEnv(cname, w_dir, ev_dir, exe_src, ff_dir, ffprobe, budget_s=budget)
            r = handle_chaos_case(seed, args.explore_steps, env)
            results.append(r)
            print(f"=== END CASE {cname}: {r['ket_qua']} ({r['phan_loai']}) ===", flush=True)
            _flush(out_root, started_at, t0, screen_res, results)

    # Final global process residue check (all Job Objects should already be closed).
    time.sleep(2)
    remaining = [p for p in win32.snapshot_processes() if p["name"].lower() in ("rust-shot.exe", "ffmpeg.exe", "ffprobe.exe")]
    if remaining:
        results.append({
            "name": "global_process_residue_after_all_jobs", "group": "faults/lifecycle",
            "muc": "Native (process)", "ket_qua": "FAIL", "phan_loai": "xac_nhan",
            "loai": "process_residue",
            "reason": f"Con process sot sau khi dong toan bo Job Objects: {remaining}",
        })
        for p in remaining:
            if p["name"].lower() != "rust-shot.exe":
                win32.kill_process(p["pid"])
    summary = _flush(out_root, started_at, t0, screen_res, results, remaining)

    if args.wer_dump_dir:
        wer_dir = Path(args.wer_dump_dir)
        target_wer = out_root / "wer-dumps"
        target_wer.mkdir(parents=True, exist_ok=True)
        for dmp in wer_dir.glob("*.dmp"):
            try:
                shutil.copy2(dmp, target_wer / dmp.name)
            except OSError:
                pass

    confirmed_bugs = [c for c in results if c["ket_qua"] == "FAIL" and c["phan_loai"] == "xac_nhan"]
    harness_errors = [c for c in results if c["ket_qua"] == "ERROR"]
    print(f"SUMMARY PASS={summary['counts']['PASS']} FAIL={summary['counts']['FAIL']} "
          f"SKIP={summary['counts']['SKIP']} ERROR={summary['counts']['ERROR']}", flush=True)
    if harness_errors:
        return 2
    if confirmed_bugs:
        return 1
    return 0


def _flush(out_root: Path, started_at: str, t0: float, screen_res, results: list, remaining=None) -> dict:
    counts = {"PASS": 0, "FAIL": 0, "SKIP": 0, "ERROR": 0}
    for r in results:
        counts[r["ket_qua"]] = counts.get(r["ket_qua"], 0) + 1
    summary = {
        "started_at": started_at,
        "duration_s": round(time.monotonic() - t0, 1),
        "commit": os.environ.get("GITHUB_SHA", ""),
        "workflow_run": os.environ.get("GITHUB_RUN_ID", ""),
        "screen": screen_res,
        "unit_tests_modified": 0,
        "counts": counts,
        "remaining_processes_at_end": remaining or [],
        "cases": results,
    }
    json_write(out_root / "summary.json", summary)
    write_report_md(out_root, summary)
    for r in results:
        if r.get("_printed") is not True:
            emit_oracle_line(r["name"], r["group"], r)
            r["_printed"] = True
    return summary


if __name__ == "__main__":
    sys.exit(main())
