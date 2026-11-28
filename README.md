<h1 align="center">Sandra Platinum 2026 - Hardware Benchmarking and Stress Testing Suite for Windows 10/11</h1>

<p align="center"><i>Sandra Platinum 2026 measures CPU, memory, cache and GPU performance with synthetic workloads and scores results against a built-in reference database. This page documents the module layout, reference comparison workflow, configuration paths, CLI switches and known Windows-specific issues for admins, overclockers and lab technicians.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-f59e0b?style=flat" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Sandra Platinum 2026 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://sah1nmichael05.github.io/sandra-platinum-2026/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#workload-comparison">Workload Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Sandra Platinum 2026 is a modular benchmark and burn-in environment. Every test is a standalone module that can run from the GUI, from a batch queue, or from the command line, and results are stored as comparison-ready records.

### What It Does

Runs arithmetic, multimedia, memory bandwidth, cache latency, disk and GPU shader workloads, then normalizes each score against a reference system so bottlenecks and overclock deltas show up as a percentage rather than a raw number.

### Who It Is For

Overclockers validating stability and gain per voltage step, IT admins commissioning fleets before handoff, hardware reviewers building repeatable result sets, and repair techs isolating a failing subsystem from a suspect machine.

### What Ships in the Build

The benchmark engine, the reference score database, the burn-in and stress loop, a report exporter (HTML, CSV, XML), the `sandra-cli.exe` helper binary, and the logging subsystem. No cloud component is required for local scoring.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 or later |
| CPU | Dual-core x64, SSE2 | 8 cores or more with AVX2 |
| RAM | 4 GB | 16 GB (32 GB for memory stress loops) |
| GPU / display | DirectX 11 adapter, 1280x720 | DirectX 12 adapter, 1920x1080 |
| Storage | 2 GB free, SSD | 20 GB free on NVMe for disk modules |
| Privileges | Standard user | Local Administrator (needed for MSR and sensor access) |

## Key Features

* **Synthetic module suite** , runs 40+ independent CPU, cache, memory, disk and GPU tests with per-module scoring.
* **Reference score matching** , maps each result to the closest reference record by CPU class, RAM speed and GPU tier.
* **Overclock delta view** , shows gain or loss per module against a saved baseline profile.
* **Burn-in loop** , repeats a selected module set for a target duration and logs pass, fail or throttle events.
* **Result export** , writes HTML, CSV, XML and JSON reports with the raw timings retained.
* **Report diff** , compares two saved result files and highlights modules that moved beyond a percentage threshold.
* **Command-line batch runs** , drives the whole engine from `sandra-cli.exe` for scripted fleet testing.
* **Sensor integration** , reads package temperature, clocks and throttling counters during a run.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\SandraPlatinum2026\config.ini` | Main engine settings, module selection defaults |
| `%LOCALAPPDATA%\SandraPlatinum2026\profiles\` | Saved baseline profiles and per-machine result sets |
| `%APPDATA%\SandraPlatinum2026\reports\` | Default export destination for HTML, CSV and XML |
| `%APPDATA%\SandraPlatinum2026\keybinds.json` | User keyboard shortcut overrides |
| `%PROGRAMDATA%\SandraPlatinum2026\reference\` | Reference score database cache, refreshed by the updater |
| `%PROGRAMDATA%\SandraPlatinum2026\logs\` | Engine, stress loop and sensor logs |

| Setting | Default | Notes |
|---|---|---|
| Temperature unit | Celsius | Celsius or Fahrenheit, applies to reports |
| Auto-update channel | Stable | Stable, Beta or Manual check |
| Save results automatically | On | Writes a JSON record after every completed run |
| Log level | Info | Verbose adds per-module timing detail |
| Telemetry | Off | Sends anonymous aggregate scores only when enabled |
| Run as elevated | Off | Needed for MSR and raw sensor access |
| Stress loop abort temperature | 95 C | Burn-in stops when the package sensor crosses this |

## Workload Comparison

| Workload | Modules | Typical runtime | Primary metric | Best for |
|---|---|---|---|---|
| CPU Arithmetic | 6 (Dhrystone, Whetstone, MMX, AVX) | 2 to 4 min | MOps/s | Core clock and IPC checks |
| CPU Crypto | 4 (AES, SHA, hashing) | 1 to 2 min | MB/s | Instruction set uplift |
| Memory Bandwidth | 3 (integer, float, copy) | 2 to 3 min | GB/s | RAM speed and timing tuning |
| Cache Latency | 6 (L1 to L3, random and sequential) | 1 to 2 min | ns | Cache and ring topology checks |
| GPU Shader | 5 (compute, texture, tessellation) | 3 to 6 min | Frames/s or MTexel/s | Graphics overclock validation |
| Burn-in Stress | 8 selectable | User-defined duration | Pass or fail events | Long-run stability under load |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Start the selected module set | `F5` |
| Stop the running module or stress loop | `Shift+F5` |
| Run a single highlighted module | `F6` |
| Open the baseline profile browser | `Ctrl+B` |
| Compare current result to saved baseline | `Ctrl+D` |
| Export the current result set | `Ctrl+E` |
| Open the log viewer | `Ctrl+L` |
| Toggle the sensor panel | `Ctrl+T` |
| Toggle the module tree pane | `Ctrl+Shift+M` |
| Copy selected scores to the clipboard as TSV | `Ctrl+C` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--run` | module ID or `all` | Executes one module or the full suite |
| `--profile` | path to profile | Loads a saved baseline profile before running |
| `--baseline` | path to result | Sets a comparison baseline for the current run |
| `--export` | `html,csv,xml,json` | Writes report formats to the export directory |
| `--loop` | `<minutes>` | Runs the selected modules repeatedly for that duration |
| `--abort-temp` | degrees C | Stops the stress loop at the given package temperature |
| `--elevated` | none | Requests MSR and sensor access at launch |
| `--quiet` | none | Suppresses console output, logs only |

```
sandra-cli.exe --run cpu_arith,mem_bw --loop 30 --export html,json --baseline "%LOCALAPPDATA%\SandraPlatinum2026\profiles\baseline.json"
```

| Exit Code | Meaning |
|---|---|
| 0 | All selected modules completed normally |
| 1 | A module returned an error or failed to initialize |
| 2 | Stress loop aborted on temperature or throttle limit |
| 3 | Invalid arguments or missing profile file |
| 4 | Elevation requested but denied |

## Troubleshooting

### Stress Loop Aborts Immediately

The burn-in stops right after starting, often with a temperature or throttle message.

1. Lower the abort temperature in Settings by 5 C and rerun.
2. Confirm the sensor panel shows non-zero package and core clocks.
3. Check the power plan is set to High Performance so the CPU is not parked.
4. Update the reference database and the sensor driver from the Tools menu.
5. If the abort code is 3, verify the module arguments in the batch file.

### Memory Modules Score Below Expected Bandwidth

Memory results sit well under the reference record for the installed kit.

1. Verify the DIMMs are running in the correct slots per the board manual.
2. Confirm the BIOS memory speed matches the profile named in Settings.
3. Close background agents that reserve large buffers, then rerun.
4. Re-run with `--elevated` so the engine can read timing registers directly.
5. Compare against a saved baseline profile to separate drift from misconfiguration.

### GPU Modules Fail to Initialize

The shader modules exit with an initialization error or skip entirely.

1. Confirm the display adapter reports DirectX 11 or later in the log viewer.
2. Update the graphics driver to the vendor's current stable release.
3. Disable any overlay or capture hook attached to the benchmark window.
4. Run the module alone with `--run gpu_shader` to isolate the failing test.
5. Check the export folder for a `gpu_init.txt` note with the adapter ID.

### Elevated Features Unavailable

MSR or raw sensor reads are blocked even though the UI runs.

1. Start the GUI or CLI with the `--elevated` flag.
2. Approve the UAC prompt; declining returns exit code 4.
3. Confirm Windows Defender does not block the kernel driver load.
4. Reboot once after a driver update so the signed driver is picked up.

## FAQ

### Why do my scores not match the built-in reference for the same CPU?

Reference records are seeded from a specific RAM speed, driver version and power plan. The engine matches the closest record, but RAM timings and package temperature shift bandwidth and latency by a few percent, so always compare against a saved baseline from the same machine.

### Does the burn-in loop change the reference scores?

No. Stress and burn-in runs are logged as stability events and excluded from the comparison table. Only single-pass module results contribute to a score comparison.

### Can I move a result set to another machine for comparison?

Yes. Copy the JSON or XML report from the export folder to the target machine, then open it with the report viewer or pass it via `--baseline`. The reference database version is embedded in the report, so mismatched revisions are flagged.

## Notes

Sandra Platinum is a trademark of its publisher; Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Reference score data is seeded by the publisher and refreshed from the update channel. Hardware vendor names are acknowledged as property of their respective owners.