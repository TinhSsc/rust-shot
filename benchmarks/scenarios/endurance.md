# Endurance / after completion

Scenarios: `endurance_60m`, `after_complete`.

- 60-minute recording checks for RAM/GDI/handle growth and CPU drift over time. Stop early if needed; the report states the real duration.
- `after_complete` checks that RAM, GDI objects, handles and threads return near baseline after stopping recording/export and hiding the bar.
