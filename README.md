# ram.cc for Windows

Based on [percosz/RAM v0.4.2](https://github.com/percosz/RAM/releases/tag/v0.4.2), commit c4da7f5feba7fa6e590db76afc5155e5c81a2cf1. Customized December 21, 2026. See LICENSE and NOTICE.md. The optional PlayerRollback companion is distributed separately from this repository.

## Getting started

Open ram.cc.exe. Keep WebView2Loader.dll and the PlayerRollback folder beside it. This unsigned portable build has automatic updates disabled. Run one copy at a time. It uses %LOCALAPPDATA%\RAM Glass for local data.

* Settings → Transfer previews preferences from RAMSettings.ini. The first run automatically loads the neighboring recent games and list limit. Account import is separate. Set up the vault before importing sign-ins.
* The Recent games clock beside the place name shows names and Place IDs. Choose a row to fill the launch box and clear the previous Job ID. Name lookups use public Roblox game data.
* Liquid Glass adds transparency controls to the sidebar. Select Clear glass to see through the window. Frosted glass and Windows Acrylic depend on Windows graphics settings.
* Player mods → Player Rollback opens the separate unsigned tool. Its build selection applies to every account using those Windows links. See its Readme.txt for restoration steps.

## Skybox

In **Player mods → Skybox**, select Daybreak, Ember, Aurora or Starlight and click Apply. Or use **Choose image** for a full 360° panorama in 2:1 PNG or JPEG format, up to 8192 × 4096 pixels and 24 MB. The app processes it locally. The six outdoor textures are shared by every account using the player installation. Restart Roblox after a change. Experiences that load their own sky may ignore the replacement.

ram.cc backs up the outdoor faces before applying changes. **Restore default** turns off reapplication and restores each build's original textures. Leave the local skybox folder in your manager data directory in place for recovery. The app checks at startup, before launching and about every 30 seconds while open. An incomplete or incompatible set is skipped and retried. If a Roblox update changes the texture format or location, the changer may need an update.

## Roblox cursors

Open **Player mods → Cursors**. Click **Choose PNG** under Standard cursor or Shift Lock cursor. Select a transparent PNG up to 4 MB and 2048 × 2048 pixels. Put the click point at the center. The standard arrows use a 64 × 64 square. Shift Lock uses 32 × 32. Click **Apply cursor** and restart Roblox. All accounts share these textures. Each cursor has its own **Restore default** button. Games may use custom pointers. The Windows pointer stays unchanged.

ram.cc stores the selected PNG and a separate backup for each build in cursor-profile.json or shift-lock-profile.json in the local manager data folder. It checks for new builds on startup, before manager launches and about every 30 seconds while open. If Roblox updates while ram.cc is closed, open ram.cc before starting the next session. **Restore default** switches off automatic reapplication and restores the original per-build arrows. It leaves a newer third-party replacement alone. Backups reflect the textures present before applying the override.

## Accounts

Use the ram.cc wordmark to expand the sidebar and access transparency controls. The main table shows Username, Alias, Description and Status. Select one account to edit its alias and description on the right. Account control opens the full settings for that account. The clock opens recent games. Use the bookmark to remember your launch defaults. The AHK button opens scripts for the selected account.

## Rogue Lineage

Right-click one or more accounts and open HUD readings. Switch Lives, Days and Silver independently or use Turn all off for those accounts. The Accounts toolbar’s Pause all button stops every HUD reader. Resume HUD restores the saved per-account choices. Disabling a reading keeps its last confirmed value. The lives and days cells share a small capture region. Disabled digits are skipped, and silver is decoded only if enabled.

The heart beside the search bar sets default row visibility. Right-click and choose Show counters, Hide counters or Follow heart toggle to override or restore the default. This only controls the display. Hover over a value for its own timestamp.

Turn on Read the in-game counter under Rogue Lineage. Tracking starts off. Launch each account and leave its game window unminimized with the bottom-center counter and the bottom-left silver coin visible. The reader requires matching frames and checks the coin before reading the amount. Unreadable silver retains its previous value and time. Hover over the coin for that timestamp. Scan all accounts refreshes all linked clients. Each client has its own confirmation state. Covered clients use a temporary client-sized Windows bitmap, one at a time. Only HUD regions are analyzed. The foreground reader uses small crops. Windows can refuse to render a background or minimized game. An arrow beside silver means the displayed amount is older than the latest HUD reading. Launch & exit is the default schedule. Every new join, including a teleport or a rejoin in the same Roblox process, starts a fresh scan. Ordinary launch scans stop after confirmation or 12 attempts.

Keep the game in front. Clicking Menu saves matching HUD readings before the start screen appears. If the HUD vanishes first, ram.cc can use numbers confirmed over the Menu button up to three seconds earlier. Hovering alone does not save. Clicking Play or detecting the start screen disappear starts a new scan even if the same client stays open. The reader waits three seconds and retries up to 16 seconds apart until all enabled fields are confirmed or the session ends. A zero balance must stay visible for at least six seconds during launch or Play. Use Scan all accounts if the HUD is obscured or your UI scale changes. An optional interval enables mid-session checks.

Keep ram.cc running. With the linked Rogue Lineage window in front and its HUD visible, close Roblox normally using its title-bar X or Alt+F4. The manager checks the counter twice at close and saves matching values once the client exits. The reading shows its source. A "Window × (preview)" reading uses a pair from just before the click, up to six seconds old. A canceled close does not immediately save anything. A forced exit, crash, obscured HUD, very quick click or late exit can leave the previous reading in place.

For this feature, a Windows shortcut observer checks for Alt+F4 only while the tracked window is in front. It passes input through and records no keystrokes. A pointer check helps detect the X. A mouse observer watches for presses in the Menu and Play areas only while the linked game is in front. It stores no coordinates and does not click anything. Launch & exit avoids continuous screen capture. Reads still use some CPU and temporary memory.

Clients → Save & close remains available if you want to check that a reading succeeded before closing the game. The client briefly comes to the front. If the HUD is unreadable, the window stays open unless you choose to close without a new reading.

The reader checks the HUD and start menu in memory. It saves only the last confirmed numbers, source and timestamp per account. Closing the client or disabling tracking preserves the reading. The eraser clears a saved reading. Game logs must identify a matching account and a recognized Rogue Lineage place. The allowlist covers 3016661674, 3541987450, 5208655184 and 12687102410. Different scaling, fonts, overlays, protected frames or minimized windows can prevent or distort a reading. Check the timestamp.

## AutoHotkey

On AHK scripts, select an account and switch on Stop all macros when this account closes to override individual exit preferences for its linked Roblox window. Stop account ends current and pending jobs for that account. Cancel queued only affects that account’s pending jobs. Stop all ends every managed job across accounts. These actions leave separately started scripts alone.

Select an account and use Add AHK. Choose a trusted local script and matching v1 or v2 interpreter. Review profiles at launch, or turn review off to run enabled matches automatically. The launch bar also offers one-time overrides. A place filter applies only to a known launch Place ID.

ram.cc waits for the linked client and optionally for a game join. Missing matches time out after three minutes. Timing follows the two-second watcher cycle. Stop a waiting or running profile from Session activity. Closing ram.cc stops managed interpreters.

Scripts run with your Windows privileges. Inspect each file and its includes. Re-save after script or interpreter changes. Arguments are stored in plain text. Each script receives RAM_ACCOUNT_ID, RAM_CLIENT_PID and RAM_PLACE_ID. Follow uses place 0. Global hotkeys affect other windows unless your script scopes them to the matching PID. The examples show an F8 tooltip only in the linked client.

## Update history

See the [change log](CHANGELOG.md) and [commit history](https://github.com/draxxb/ram.cc/commits/main/). Each published change is recorded in Git. The app never publishes local edits or personal files.

## Source build

This fork updates the Windows shell, React interface, local store, launch profiles, transfer and counter reader. See docs/BUILD.md for upstream prerequisites. Use Rust 1.100, Node 24 with npm and Windows build tools. From the app folder run npm ci and npm run build. Then run cargo build --locked --release -p ram-tauri from the source root. The output is target/release/ram-cc.exe. Rename it to ram.cc.exe when packaging.

The supplied build used Windows GNU x64 with MinGW-w64, release LTO off and 16 codegen units. GNU builds require the generated WebView2Loader.dll. The companion is expected at PlayerRollback/PlayerRollback.exe and verified against its supplied SHA-256 hash. Third-party executables and user data are excluded from the source archive.
