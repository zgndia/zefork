# Troubleshooting (Windows)

Common setup and runtime issues for **ZeFork** (`zgndia/zefork`), verified against `packages/desktop/src/main.rs`, `cli.rs`, `app_settings.rs`, and `providers/cpu/cpu_provider.rs`.

If your issue is not listed here, [open an issue on `zgndia/zefork`](https://github.com/zgndia/zefork/issues) and include verbose logs as described below.

## Windows SmartScreen warning on unsigned MSI

Prebuilt Windows installers (`zefork-v*-x64.msi` and `zefork-v*-arm64.msi`) from [ZeFork Releases](https://github.com/zgndia/zefork/releases/latest) are currently unsigned, so Windows SmartScreen may show an "unrecognized app" prompt on first launch.

Do **not** disable Microsoft Defender or SmartScreen globally. Instead, verify the specific installer file you downloaded first:

1. **SHA-256 checksum:** Compare against the `SHA256SUMS.txt` attached to the same release:

   ```powershell
   Get-FileHash .\zefork-v<version>-x64.msi -Algorithm SHA256
   ```

2. **GitHub build provenance attestation** (requires [GitHub CLI](https://cli.github.com/)):

   ```powershell
   gh attestation verify .\zefork-v<version>-x64.msi --repo zgndia/zefork
   ```

After the hash or attestation matches, you can proceed through SmartScreen for that verified installer via **More info** → **Run anyway**.

## Missing or outdated WebView2 runtime

ZeFork uses Tauri and depends on the **Microsoft Edge WebView2 Evergreen** runtime on Windows. If WebView2 is missing or outdated, ZeFork will fail to start or render widgets.

- Install or update the Evergreen runtime from Microsoft: [Microsoft Edge WebView2](https://developer.microsoft.com/en-us/microsoft-edge/webview2/).
- If widgets serve stale assets after an update, stop `zefork.exe` and clear the WebView cache at `%APPDATA%\zefork\webview-cache` (resolved via Tauri `BaseDirectory::Data` + `zefork/webview-cache`), then relaunch ZeFork.

## `cpu.gpuUsage` is `null` (or GPU pill is hidden)

The `gpuUsage` field on the `cpu` provider is **Windows + NVIDIA only**:

- On macOS and Linux, `gpuUsage` always returns `null`.
- On Windows, `CpuProvider` tries to load `nvml.dll` and call `nvmlInit_v2`, `nvmlDeviceGetHandleByIndex_v2(0)`, and `nvmlDeviceGetUtilizationRates`.
- If `nvml.dll` cannot be loaded, lacks those exports, fails to initialize, or returns an error for GPU index `0`, ZeFork falls back to running:

  ```powershell
  nvidia-smi --query-gpu=utilization.gpu --format=csv,noheader,nounits
  ```

  (launched without a console window via `CREATE_NO_WINDOW`).

- If `nvidia-smi` is not found (`ErrorKind::NotFound`), ZeFork caches that result for the current `CpuProvider` lifetime so it does not repeatedly spawn a missing executable. After installing or updating NVIDIA drivers, restart ZeFork.
- On AMD, Intel, or headless hosts without `nvml.dll`/`nvidia-smi`, `cpu.gpuUsage` returning `null` is expected and the starter bar hides the GPU pill.

## Config directory resolution and key files

When launched without `--config-dir`, ZeFork resolves its config directory in this order:

1. `%USERPROFILE%\.zefork` (preferred)
2. `%USERPROFILE%\.glzr\zebar` (reused automatically **only if** `%USERPROFILE%\.zefork` does not exist and `%USERPROFILE%\.glzr\zebar` already exists)

You can override this path explicitly on startup:

```powershell
zefork startup --config-dir "C:\path\to\config"
```

Key files and directories used by ZeFork:

| Purpose                        | Path                                                                                                                                                         |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Settings                       | `<config_dir>\settings.json`                                                                                                                                 |
| Error log (`ERROR` level only) | `<config_dir>\errors.log`                                                                                                                                    |
| Marketplace metadata           | `<config_dir>\.marketplace\`                                                                                                                                 |
| WebView cache                  | `<OS app data>\zefork\webview-cache`                                                                                                                         |
| Downloaded packs               | `<OS app data>\zefork\downloads` (falls back to `<OS app data>\zebar\downloads` if `zefork\downloads` is empty or missing and the legacy folder has entries) |
| Config migration state         | `<OS app data>\zebar\.migrations.json`                                                                                                                       |

On first run (when `settings.json` does not exist yet in `<config_dir>`), ZeFork checks whether `glazefork` or `glazewm` is available on `PATH` (via `where` on Windows) and defaults startup to `with-glazewm` if found, or `vanilla` otherwise.

## Single-instance behavior

ZeFork enforces a single running instance via `tauri-plugin-single-instance`:

- Running `zefork` with **no subcommand** while an instance is already running does nothing if at least one widget window is still open. If all widgets were closed or destroyed (for example, after a window manager restart), ZeFork re-runs `startup` to recreate them.
- Running `zefork startup`, `zefork start-widget`, or `zefork start-widget-preset` forwards that command to the already running instance and exits the new process.
- Running `zefork query monitors` runs standalone without connecting to a running instance of ZeFork. It reads the monitor list from `MonitorState::new` in its own process and prints it before single-instance handling runs, so no running `zefork.exe` is needed.

If you need a clean restart (for example, after driver or config changes), exit the existing `zefork.exe` from the system tray (or stop the process) before launching it again.

## Collecting verbose logs for bug reports

In Windows release builds, `zefork.exe` attaches to the parent console so CLI logs are printed to stdout/stderr. Stop any running instance first, then launch with debug logging:

```powershell
zefork startup -v
```

Equivalent verbosity options on `zefork startup`:

- `-v` / `--verbose`: sets log level to `DEBUG`
- `-q` / `--quiet`: sets log level to `ERROR` (conflicts with `-v`)
- `--log-level <debug|info|warn|error>` (or `LOG_LEVEL` environment variable): overrides `-v` and `-q`

Without those flags, the default stdout log level is `INFO`. Note that `-v`/`-q`/`--log-level` are parsed on the `startup` subcommand only; other subcommands default to `INFO`.

Regardless of console verbosity, `ERROR`-level events are always appended to `<config_dir>\errors.log`. When filing a bug report on [`zgndia/zefork`](https://github.com/zgndia/zefork/issues), attach any relevant lines from `errors.log` alongside the output of `zefork startup --log-level debug`.
