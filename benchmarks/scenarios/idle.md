# Idle / hidden / toolbar

Scenarios: `toolbar_open` (capture bar visible), `hidden_idle` (bar hidden in tray waiting for hotkey).

- Sampling is read-only (OS counters, no input injected).
- Keep the app in the requested state while the sampler runs.
- GDI/USER object counts and process-tree RAM/CPU are recorded; GPU is `NOT_MEASURED` when Windows exposes no GPU Engine counter for the PID.
