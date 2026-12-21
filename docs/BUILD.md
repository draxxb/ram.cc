# Building RAM

RAM is a Rust workspace (the core and the Windows layer) plus a Tauri 2
application whose front-end is React + TypeScript built with Vite.

## Requirements

- Windows 10 version 1809 or later, x64, with the **WebView2 runtime** (part
  of Windows 11 and current Windows 10; also installed by Microsoft Edge).
- Rust, the version pinned in `rust-toolchain.toml` (rustup installs it
  automatically), with the `x86_64-pc-windows-msvc` target.
- Visual Studio 2022 Build Tools with the "Desktop development with C++"
  workload (MSVC linker and Windows SDK, which provides `rc.exe`).
- Node.js 20 or later with npm.

```powershell
winget install Rustlang.Rustup
```

```powershell
winget install OpenJS.NodeJS.LTS
```

```powershell
winget install Microsoft.VisualStudio.2022.BuildTools --override "--add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

## Step by step

The MSVC linker fails on very long paths; point Cargo at a short target
directory if the checkout is deep:

```powershell
$env:CARGO_TARGET_DIR = "$env:USERPROFILE\wpt"
```

```powershell
cd app; npm ci; npm run build; cd ..
```

```powershell
cargo build --release -p ram-tauri
```

The result is `$env:CARGO_TARGET_DIR\release\ram-cc.exe`, a single executable
with the front-end embedded. Debug builds embed it too (the `custom-protocol`
feature is on by default), so `cargo build -p ram-tauri` always yields a
working app after `npm run build`.

## Development loop

```powershell
cd app; npm run tauri dev -- --no-default-features
```

Starts Vite with hot reload and a debug app pointed at it (turning the
default feature off is what makes the app load from the dev server).

## Manual updates for ram.cc

Only Settings → Check for updates requests the signed manifest from the latest stable release of draxxb/ram.cc. The user must approve before ram.cc downloads an executable. On exit ram.cc verifies the file again and keeps the old launcher beside it for rollback. Support files stay in place.

For a release, bump the version in Cargo.toml under app/src-tauri, tauri.conf.json, package.json and their lockfiles. Add a matching second-level version heading to CHANGELOG.md. Test and build the release, remapping private build paths. Copy the Windows x64 build to ram.cc.exe and run this command from the repository root using PowerShell 7 on the signing account.

```powershell
./scripts/sign-release.ps1 -Executable ./ram.cc.exe -Destination ./latest.json
```

The signing script uses the release owner's non-exportable Windows CNG ECDSA P-256 key. Preserve access to that Windows profile. A new signing key requires distributing a trusted build with the new public key. Forks need their own key and repository in cmd_update.rs.

Publish ram.cc.exe and latest.json together on a GitHub release tagged v followed by the same version. Publish the full portable folder separately when dependencies change. The in-app update covers only the executable.

## Tests

```powershell
cargo test --workspace
```

- `ram-core` tests are pure Rust (vault, importer/exporter, ticket flow,
  login-check classification, status rules, client settings files, client
  log parsing).
- `ram-win` tests spawn short-lived child processes to exercise the Windows
  layer. Some tests are `#[ignore]` (network, interactive UI, and
  `sysbrowser::brave_round_trip`, which opens a Chromium browser on a scratch
  profile); run them with `cargo test -p ram-win -- --ignored`.

## Layout

| Path | Contents |
|---|---|
| `crates/ram-core` | Model, store, vault, importer/exporter, Roblox API flows, status rules. No Windows dependency. |
| `crates/ram-win` | Windows implementations: processes, jobs, windows, Hello, DPAPI, WinHTTP, multi-instance, protocol launch, launcher detection, the system-browser DevTools client. |
| `app/src-tauri` | The Tauri shell: state, commands, the client watcher, Open Browser, the updater. Builds `ram-cc.exe`. |
| `app/src` | React front-end: views, dialogs, themes. |
| `crates/ram-app` | The earlier native Win32 shell, kept for reference; not built. |
| `scripts/` | Packaging and benchmark scripts. |
| `docs/` | Audit, research, decisions, migration, support matrix, benchmarks. |

## Data

`%LOCALAPPDATA%\RAM\` holds `store.json` (accounts and settings, with
`store.json.bak`), `vault.bin` (encrypted cookies), `browser-profiles\<id>\` (each
account's browser profile; its cookies are wiped when the window closes) and
`RAM.log` (dated, levelled, redacted). `RAM_DATA_DIR` overrides the folder.
