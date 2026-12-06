# capslang-rs

A tiny Windows background utility:

| Keys               | Action                              |
|--------------------|-------------------------------------|
| `CapsLock`         | Switch to the next keyboard layout  |
| `Shift + CapsLock` | Toggle CapsLock                     |

- Event-driven low-level keyboard hook: 0% CPU when idle, ~100 KB binary.
- No window, no tray icon, no config, no network access.
- Only one instance runs at a time.

## Install

Download `capslang-<arch>.exe` from [Releases](../../releases):

| Windows            | File                        |
|--------------------|-----------------------------|
| 64-bit (most PCs)  | `capslang-x86_64.exe`       |
| ARM (Snapdragon)   | `capslang-aarch64.exe`      |
| 32-bit             | `capslang-i686.exe`         |

Run it. To start it at logon, put a shortcut into `shell:startup`, or register a task
(elevated PowerShell, so it also works in apps running as administrator):

```powershell
Register-ScheduledTask -TaskName "capslang" `
  -Action (New-ScheduledTaskAction -Execute "C:\path\to\capslang.exe") `
  -Trigger (New-ScheduledTaskTrigger -AtLogOn) `
  -Settings (New-ScheduledTaskSettingsSet -ExecutionTimeLimit 0) `
  -RunLevel Highest -Force
```

To stop it, end `capslang.exe` in Task Manager.

## Build

```powershell
cargo build --release
```

The binary is `target\release\capslang.exe`.
