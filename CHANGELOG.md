# Changelog

## 0.5.17

- Recognize the compact HUD font for day 158 and similar values. A missing digit on one side of the divider no longer blocks the other side.
- Retry a Play click when a bright background obscures the start screen labels.
- Keep checking changed readings while waiting for the balance. Show an arrow beside each value carried over from an earlier reading.

## 0.5.16

- Apply a macro folder to multiple accounts or whole groups. Uncheck exceptions, search by name or group and review the recipients before saving.
- Right-click an account or a selection in Accounts to apply a folder directly.
- Skip the source and existing folders with the same name. Validate all recipients before saving the batch.

## 0.5.15

- Organize AutoHotkey profiles into collapsible folders per account. Move scripts, rename folders or remove a folder while keeping the scripts.
- Enable or disable a folder for future launches and choose a folder for a single launch in the review window.
- Copy a folder to another account with independent settings. Copies start disabled unless you keep the original switches.

## 0.5.14

- Gacha recognizes Xenyari’s reminder to examine the previous scroll. It dismisses the centered Bye, skips payment and uses the remaining seated time when enabled.
- If the chair hides Xenyari, the player can open the shop during a 35-second wait. Gacha and the manual return button check for a recognized single Bye before Menu and on retries. A day reminder never counts as a scroll delivery.

## 0.5.13

- Gacha aims closer to the centered Bye on the delivery receipt and confirms dismissal across two frames. It can retry a missed click twice while the same receipt remains visible. There is no payment retry.
- A second OCR scale helps with small text. The helper checks again after the debit for delayed receipts and warns when a purchase remains unresolved.

## 0.5.12

- Select an account and type a username prefix to jump through the filtered list, including folded groups. The shortcut is inactive in text fields and when usernames are hidden.
- Added a narrow leading 8 to the silver reader while preserving its confidence checks.
- Gacha verifies the single-button scroll delivery receipt before dismissing it. A confirmed delivery and exact debit at the roll cap can use the remaining seated time even if the scroll name is unclear. Another payment still requires a verified new scroll and fresh offer.

## 0.5.11

- Stay seated for days keeps the unused time after a verified Gacha roll, with the same early return deadline. Turn it off per account.
- Test NPC click waits for your creature choice and selects Bye only on the verified Xenyari offer. Regular Gacha keeps the approved Auto Pay path separate. A lingering offer cannot trigger a second charge.
- While waiting for the player, brief gaps in shield visibility pause shop input. The helper rechecks the shield before proceeding.
- Added a front view check for Xenyari when the shield tints the uniform blue.

## 0.5.10

- Return to Menu lets you retry after an interruption without starting Play or interacting with the shop.
- Gacha leaves at least 30 seconds for the Menu return. If Menu stays blocked, finish the prompt in game and release the mouse. The helper retries for up to 24 seconds and checks for Play twice.
- A warning chime signals a blocked return. Mana updates no longer hide the last Gacha result, including the click count and time to return.

## 0.5.9

- Gacha deselects the chair after sitting. Menu recognition checks the button frame when the pointer changes its color.

- Gacha recognizes Xenyari from either side, including when the player obscures one shoulder. It rechecks the target over several frames before a single click.
- Added Test NPC click from the Play screen. It equips the chair, tries the NPC once and attempts Menu without making a purchase.
- Separate status messages identify a missing NPC, an obscured Menu button or a moved pointer.

## 0.5.8

- Gacha equips the Day Farm chair after Play, waits for each manual creature choice and resumes on the verified 250 silver offer.
- Set a target scroll and approve a per-run spending cap. Each new roll requires a confirmed debit and a new visible scroll. Check the inventory reader without spending.
- Reuse the Day Farm cutoff and menu delay across chair cycles. The return timer keeps running during OCR.

## 0.5.7

- Use Find moves on the Automation tab to refresh key lists without switching tabs or enabling cooldowns.

- Added an optional Gacha assistant with an NPC check, a visible blue shield check, a hotbar scroll target and an early Menu timer based on Day Farm. You can authorize a single 250 silver offer for that run. CAPTCHA completion stays manual.
- Day Farm brings the selected game forward and detects Play before clicking. Test Play stops when the in-game HUD loads.
- A round waits for the HUD before using the chair, and confirms the start menu before counting a completed round.

## 0.5.6

- Follow now checks extra repeated letters in both automatic suggestions and manual search. Exact usernames still win.
- Clicking Follow without a selected account opens a searchable account picker. A pending search checks the spelling before handing off the target.
- Follow shows which target is being resolved, and keeps ambiguous names available to choose from.

## 0.5.5

- Enabling Mana overlay now looks for the bar in the selected foreground game and retries as the HUD loads. The individual switch enables the percentage if no display has been chosen.
- The reader measures the empty track against the frame brightness instead of using a list of mana colors. It handles dark scenes and red cast guides.
- Mana and hotbar positions now keep separate window sizes. Resizing the game can trigger a new mana scan without discarding saved move edits.

## 0.5.4

- New users can download **ram.cc-v0.5.4-windows-x64.zip**, extract the whole folder and open **ram.cc.exe**. Requires Windows x64 and Microsoft Edge WebView2 Runtime.
- Fresh copies start with an empty profile. No preset game, Follow target, accounts, scripts or automatic imports. Multi-instance mode, HUD tracking, life colors and performance tweaks start off.
- Rogue Lineage shows live accounts at the top of the picker. Click the Live count to filter the list.
- Rogue Lineage → All accounts applies selected counter, overlay, tool and launch settings in one step. Include or exclude accounts by name, group or live status.
- Fixed the live mana percentage reading 0% for orange mana, including bars with dark red cast guides.
- Existing users can keep their profiles by using Settings → Check for updates. PlayerRollback and AutoHotkey are optional and separate.

## 0.5.3

- Follow now ranks public Roblox usernames by spelling distance and fills in a clear closest match after a short pause. Undo or Escape restores the original spelling.
- Exact usernames stay unchanged. Short, tied or uncertain matches remain selectable. A correction never launches Roblox on its own.

## 0.5.2

- Sort accounts inside each group by lives, silver, days, username, Robux or last use. Toggle the direction or return to manual order.
- Collapse groups and drag their handles to rearrange them. Group order, sorting and collapsed sections are saved locally.
- Added public Roblox username suggestions to Follow. Choose a spelling with a click or the arrow keys and Enter.

## 0.5.1

- Added the ram.cc creator credit to Settings and the project README.
- ram.cc remembers your last window size when you close it. Closing while maximized keeps both the maximized state and your previous window size.
- Restored windows adapt to the current display scale and available desktop space.

## 0.5.0

- Added manual updates in Settings. Check GitHub, read the release notes and choose whether to install on exit.
- Added a Life colors switch and opacity slider. One life has a soft red tint, two lives stay neutral and three lives have a faint green tint.
- Preserved the existing HUD, overlays, accounts and settings when updating the portable launcher.

## ram.cc · 2026-12-21

- Added a translucent red warning on account rows with one confirmed life. Selecting the row deepens the red and keeps its selection stripe.
- Fixed missed Menu and Play balances when a leading 5 changes with lighting. Menu checks the coin first and confirms counters separately. Play saves confirmed silver while other counters finish loading.
- Added translucent key-tab cooldowns with progress lines and paired M1/M2 values. Fixed Snowglobe Chair recognition and existing unedited labels. Added duplicate scale detection and separated overlapping spell ranges.
- Separated mana sampling from UI timers, rejected dark red cast guides, and added measured sample and draw timings to the Mana page.
- Fixed empty mana reading as 2%, moved the live percentage above the bar, reused capture buffers and shortened the sampling interval. Added checks for wrapped move names, missing bars and low mana.
- Added per-account Rogue Lineage tools with button-driven hotbar OCR, editable cooldowns, mana readings, spell ranges and four opt-in automation workflows. Added a local sequence simulator and sound test.
- Added four built-in skies, a 2:1 panorama importer and automatic skybox reapplication. Each build has its own original outdoor textures for restoration.
- Added a separate Shift Lock cursor and independent restore controls in Player mods.
- Added local PNG cursor previews, automatic reapplication to new Player builds and a Restore default action with per-build backups.
- Switched from RAM Glass to a lowercase white and green wordmark across the sidebar, window and Windows icons. Kept the existing data folder.
- Added Menu saves, Play retries and a settling period for a zero silver balance. Disabled counters keep their original timestamps.
- Separated HUD confirmation by client and added background window checks and Scan all accounts.
- Added recognition for a narrow 5 in four-digit balances and a regression test for 6,095.
- Fixed narrow digits after the thousands separator and marked older silver readings in the account list.
- Reduced repeated account searches, group counts and per-client log list allocations.

## RAM Glass · 2026-12-21

- Added translucent themes and a compact account table with recent games, place names and IDs. Moved settings transfer into Settings.
- Added per-account script profiles, cleanup on client exit and support for an optional external PlayerRollback utility.
- Added opt-in Rogue Lineage tracking for lives, days and silver, per-account toggles, and closing via X or Alt+F4.

## Upstream history from percosz/RAM

## 0.4.2 (2026-11-21)

### New
- **Tutorial.** The first time RAM starts, a one-minute tour points at each part of the app in turn: adding and importing accounts, the list, joining a game, an account's details, Clients, Diagnostics, performance settings and the vault. Skip it at any step. **Settings → Tutorial** (at the very bottom) repeats it. If you already use RAM, it shows once after this update.

## 0.4.1 (2026-11-21)

### New
- **Update prompt on launch.** When a newer RAM is out, a dialog says so a moment after start, with the release notes and two choices: **Update now** or **Later**. Later keeps the "available" button in the sidebar for the rest of the session.

### Fixed
- **The sign-in queue types the login for real.** It used to set the fields from page script, which Roblox's page often ignored or wiped while it was still loading, and Sign in was not pressed. RAM now waits until the page and the form are fully loaded, types the username and password through the browser's own input channel, checks that both stuck (and types again if the page cleared them), presses Enter, and clicks Sign in with a real mouse click if the form did not react.
- **The automatic update check often never ran.** Its timer was cancelled by the first refresh of the account list after start, so a new version was only found by pressing "Check now".
- **A client you closed yourself was recorded as a crash** when it was ended from outside the game window (Task Manager's End task, a bootstrapper or another tool closing it). Such a client stops without a closing line in its log, exactly like a crash; RAM now reads the process exit code and only records a crash for a real exception, a hang, or a crash dump. The exit code is written to the debug log.

## 0.4.0 (2026-11-21)

### New
- **Bulk add from `username:password`.** Paste lines into Add → Add many at once. RAM opens Roblox's sign-in page in your browser for one account at a time, fills it in and submits it; you solve any check, RAM saves the session and moves to the next. Skip and Stop buttons; closing the browser window stops the queue. Cookie lines in the same paste are still added straight away.
- **Saved passwords (optional).** Passwords from the queue, and passwords stored in an imported AccountData.json, are kept encrypted in the vault. Right-click → Copy → Password or username:password, behind Windows Hello or the master password. Each account shows how it was signed in: *cookie only*, *browser sign-in*, or *login + password*.
- **Import finds your file.** The Import dialog searches Desktop, Downloads, Documents, your user folder, OneDrive and other drives for `AccountData.json` and its backups (`.backup`, `.bak`, `.old`), and you can pick a file directly.
- **Password-protected AccountData.json.** Enter the password you set in Roblox Account Manager and RAM unlocks the file for the import. The file is not changed and the password is not stored.
- **Running clients** (Settings): minimize on launch, start clients tiny, mute on launch, a CPU limit and efficiency mode for clients in the background, memory trim on a schedule, and a bandwidth limit (a Windows network policy; asks for administrator approval). Never applied to Main or Full quality accounts.
- **Volume 0** for alt clients (Roblox's own volume, restored afterwards).
- **Minimize all / Restore all** in Clients.
- **Browser choice** in Settings → Launching: follow the Windows default, or pin Brave, Chrome, Edge or Vivaldi.
- New app icon.

### Fixed
- A changed default browser was ignored on newer Windows 11 builds, which record the choice in a new registry key. A profile created by another browser is reset when the browser changes.
- Accounts stayed on "Client starting…" after the client was running or closed. The line now clears when the client is seen, when it exits, and after two minutes at most.

### Changed
- Performance starts at **Roblox defaults (off)**; the three presets are a selector that shows which one is active.

## 0.3.2 (2026-11-21)

### Fixed
- **Start-up took up to 30 seconds.** RAM probed every browser profile for a leftover DevTools port before showing its window, and Windows takes two seconds to refuse each dead port. The probe is now short, cleans up the leftover file, and runs after the window is up. Measured on a real data folder with seven stale profiles: 28.8 s before, 0.65 s after.

### New
- **Right-click an account** (or a selection): Join Server, Open Browser, Check sign-in, Copy (username, alias, user ID, profile link, cookie), Paste cookie, Set as Main, Favorite, Full quality, Move to group, Sort all by username, Remove cookie, Remove account.
- **Drag accounts to reorder them.** Drag one row or a ticked selection; dropping into another group moves it there.
- **Hide usernames** (Settings → Appearance, or the eye button in the toolbar): shows only the first three characters, for screenshots and streams.
- A sign-in done in an account's browser window, or a cookie Roblox renews there, is saved to the vault by itself.

### Changed
- The details pane keeps Open Browser and Check; Reveal cookie, Capture session and Set cookie are gone (use right-click → Copy → Cookie, and Paste cookie). A pasted cookie is checked with Roblox and refused if it belongs to a different account.
- The webview's own right-click menu (Back, Refresh, Print) no longer appears.

## 0.3.1 (2026-11-21)

### Fixed
- **Reveal cookie froze RAM.** The Windows Hello prompt was shown from the UI thread, which it needs for its own message loop; it now runs on a worker thread and is attached to RAM's window the way desktop apps must.
- Multi-instance no longer gives up when another program holds `ROBLOX_singletonEvent` as a different kind of object (Bloxstrap-style launchers); the mutex, which is what the client checks, is still held.
- Faster start and lighter checks: the Windows Hello availability query is cached, a batch check takes one snapshot instead of one per account, and the window opens dark instead of flashing white.

## 0.3.0 (2026-11-21)

### New
- **Add an account** the RoALT way: *Sign in with Roblox* opens your browser on Roblox's sign-in page and RAM captures the session by itself; *Paste a cookie*; *Add many at once* (cookies one per line, `user:pass:cookie` lines keep the cookie). The username comes from Roblox. The vault can be set up with one click from the dialog.
- Roblox headshots in the account list and details (public thumbnails API, refreshed daily).
- **Open Browser** opens your default browser (Brave, Chrome, Edge, Vivaldi) signed in as the account, each account in its own browser profile. The profile's cookies are wiped when the window closes; the vault stays the only store.
- Tick boxes on every row and group header: pick any set of accounts without holding Shift or Ctrl.
- The launch bar shows the name of the place you typed, or says when the ID is not a Roblox place.
- Row sizes: Compact (one line), Normal, Comfortable, Large.
- **Performance** (Settings): FPS cap, lowest graphics, lighter rendering (MSAA, texture quality, rendering mode, gray sky, no grass, lowest render quality, paused lighting) and custom FastFlags for alt clients, applied just before each launch and put back once the client has read them. Per-account FPS cap and Full quality; the Main account is never touched. Presets: Max alts, Balanced, Roblox defaults.
- **Diagnostics**: crash history (how each client ended, with the reason from its log, CSV export, open the log) and RAM's own log with level filters and a redacted "Copy diagnostics".
- Auto-update from GitHub Releases: offered in the sidebar, installed on your click, "What's new" shown once after.

### Changed
- Rows show the Roblox username first; the alias and description sit underneath and are edited in the details pane.
- Import can move the cookies of accounts that are already in RAM (re-run the import with the cookie switch on).
- The Classic layout is gone.
- RAM.log now carries dates and levels.

## 0.2.0 (2026-11-21)

- Tauri 2 + React shell; Place ID / Job ID / Follow launching; RoALT-style login check; browser profiles; import/export; cookie vault; themes.
