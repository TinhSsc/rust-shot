# Background / Open UI

Functions: **Chạy nền / Background (tray)** and **Mở giao diện / Open UI**.

- Sampling is read-only (OS counters). Keep the requested state during the sampling window.
- Process-tree RAM/CPU include child processes; GPU is `NOT_MEASURED` when Windows exposes no GPU Engine counter for the PID.
