# ram.cc for Windows

**Made by draxx** · Discord `feigne`

Based on [RAM v0.4.2](https://github.com/percosz/RAM/releases/tag/v0.4.2), commit c4da7f5feba7fa6e590db76afc5155e5c81a2cf1. Customized December 21, 2026. See LICENSE and NOTICE.md. The optional PlayerRollback companion is distributed separately from this repository.

## Jump to an account

Select an account row and type the beginning of its username. Keep typing within a second to narrow the match. Pause for a second or press Escape to start again. The jump respects the current filters, reveals folded groups temporarily and leaves your saved group layout intact. Hide usernames disables this shortcut.

## Getting started

1. Download the **Windows x64 ZIP** from [the latest release](https://github.com/draxxb/ram.cc/releases/latest).
2. Extract the entire ZIP to a new, writable folder. Keep **WebView2Loader.dll** and **ram.cc.fresh** beside the executable.
3. Open **ram.cc.exe**. Choose **Add account** when ready. No build tools are required. If Windows needs the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/), install it and open ram.cc again.

**Fresh profiles** start empty with optional tools off. Multi-instance mode, HUD tracking, life colors and performance tweaks are opt-in. No accounts, cookies, scripts, saved launch targets, custom cursors or skyboxes ship with the ZIP. The empty ram.cc.fresh marker selects an isolated profile even when another copy of ram.cc has already been used on this PC.

On first launch ram.cc creates a local identifier called `.ramcc-profile` beside the executable. Keep it with your installation. Your account data and vault live separately under `%LOCALAPPDATA%\ram.cc\Profiles`. Use Settings to open the active data folder. Share the original release ZIP and keep your data directory private.

**Updating an existing copy** · Choose Settings → Check for updates. A manual update replaces only ram.cc.exe on exit. Older installations keep their original data directory. Use the new-user ZIP in a separate folder if you want a blank profile. Run one copy at a time.

* Resize the launcher and close it normally to save its size. Closing it maximized also preserves the size to return to when you restore the window.
* Settings → Life colors controls the optional row tints. When enabled, the default opacity is 12% for one life and about 5% for three lives. Two lives stay neutral.
* Settings → Transfer previews preferences from RAMSettings.ini when requested. Account import is separate. Set up the vault before importing sign-ins.
* The Recent games clock beside the place name shows names and Place IDs. Choose a row to fill the launch box and clear the previous Job ID. Name lookups use public Roblox game data.
* Liquid Glass adds transparency controls to the sidebar. Select Clear glass to see through the window. Frosted glass and Windows Acrylic depend on Windows graphics settings.
* Player mods → Player Rollback opens the separate unsigned tool. Its build selection applies to every account using those Windows links. See its Readme.txt for restoration steps.

## Shared settings

Open **Rogue Lineage → All accounts**. Choose All, Live or None, then check individual accounts. Search by name or group and use Include shown or Exclude shown to adjust the list. Choose changes across Counters, Overlays, Tools and Launch. Keep preserves each existing value. Review the count before applying. This is a one-time edit. Exclusions are remembered for the next edit, and new accounts start with their own defaults.

HUD tracking must be enabled in Counters to collect readings. For live mana, turn on both Mana overlay and Live percentage, then bring the selected Roblox window to the front. The reader finds the bar automatically and checks for the empty track across different mana colors. Recipes, moves, calibration and private fields remain separate. Tools still require manual start.

## Live accounts

In Rogue Lineage, live accounts appear at the top of the account picker. Click the **Live** count to show only connected accounts. Click again for the full list. Each account counts once, even if it has several windows. If the selected player disconnects, the list expands without switching tools to another player.

## Account groups

Click a group name to collapse or expand it. Drag the dotted grip to place the group before or after another group, or focus the grip and press ↑ or ↓. Clear any search or group filter to move entire groups. Group order and preferences are saved automatically.

Use the menu on each header to sort its accounts. The arrow reverses direction. Unknown readings and disabled counters go last. Choose Manual to get back to your own account order. Searching temporarily opens matching groups.

In Follow, type at least three characters and pause. ram.cc looks up possible spellings using public Roblox usernames. For names of five or more characters, a unique close match can fill the field automatically. Click Undo or press Escape to restore your text. An exact username stays in place even when it resembles another player. Select other suggestions with a click or the arrow keys and Enter. Both automatic lookup and the magnifier check repeated letters. Check the username and click Follow to join. If no local account is selected, search the account picker, select your account, then confirm the target. With multiple possible usernames, choose the player first.

The closest match is based on the verified results Roblox returns. The magnifying glass runs a broader search. Rate limits can reduce the results. These lookups send the typed name and possible spellings to Roblox without account cookies. The account filter stays local.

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

Turn on Read the in-game counter under Rogue Lineage. Tracking starts off. Launch each account and leave its game window unminimized with the bottom-center counter and the bottom-left silver coin visible. The reader requires matching frames and checks the coin before reading the amount. Unreadable silver retains its previous value and time. Hover over the coin for that timestamp. A visible life count of 1 turns the account row red. Selection deepens the tint. A new reading or clearing the count removes the warning. Scan all accounts refreshes all linked clients. Each client has its own confirmation state. Covered clients use a temporary client-sized Windows bitmap, one at a time. Only HUD regions are analyzed. The foreground reader uses small crops. Windows can refuse to render a background or minimized game. An arrow beside a counter means it was retained from an earlier reading. Lives, days and silver are confirmed independently. Launch & exit is the default schedule. Every new join, including a teleport or a rejoin in the same Roblox process, starts a fresh scan. Ordinary launch scans stop after confirmation or 12 attempts.

Keep the game in front. Clicking Menu saves matching HUD readings before the start screen appears. Each counter needs two matching readings. A missed digit can be retried without dropping the other counters. After Play, confirmed silver is saved even while the other counters are loading. If the HUD vanishes first, ram.cc can use numbers confirmed over the Menu button up to three seconds earlier. Hovering alone does not save. Clicking Play or detecting the start screen disappear starts a new scan even if the same client stays open. The reader waits three seconds and retries up to 16 seconds apart until all enabled fields are confirmed or the session ends. A zero balance must stay visible for at least six seconds during launch or Play. Use Scan all accounts if the HUD is obscured or your UI scale changes. An optional interval enables mid-session checks.

Keep ram.cc running. With the linked Rogue Lineage window in front and its HUD visible, close Roblox normally using its title-bar X or Alt+F4. The manager checks the counter twice at close and saves matching values once the client exits. The reading shows its source. A "Window × (preview)" reading uses a pair from just before the click, up to six seconds old. A canceled close does not immediately save anything. A forced exit, crash, obscured HUD, very quick click or late exit can leave the previous reading in place.

For this feature, a Windows shortcut observer checks for Alt+F4 only while the tracked window is in front. It passes input through and records no keystrokes. A pointer check helps detect the X. A mouse observer watches for presses in the Menu and Play areas only while the linked game is in front. It stores no coordinates and does not click anything. Launch & exit avoids continuous screen capture. Reads still use some CPU and temporary memory.

Clients → Save & close remains available if you want to check that a reading succeeded before closing the game. The client briefly comes to the front. If the HUD is unreadable, the window stays open unless you choose to close without a new reading.

The reader checks the HUD and start menu in memory. It saves only the last confirmed numbers, source and timestamp per account. Closing the client or disabling tracking preserves the reading. The eraser clears a saved reading. Game logs must identify a matching account and a recognized Rogue Lineage place. The allowlist covers 3016661674, 3541987450, 5208655184 and 12687102410. Different scaling, fonts, overlays, protected frames or minimized windows can prevent or distort a reading. Check the timestamp.

## AutoHotkey

Open **AHK scripts**, choose an account and select **New folder**. Use the folder’s **+** to add a profile or the menu on an existing script to move it. Click the folder name to collapse it. Removing a folder returns its profiles to **Unfiled**. Folder changes leave local files and their approvals intact.

**Enable all** and **Disable all** change saved launch settings for the folder. Use **Review scripts before launch** to select or skip a whole folder just once. Only enabled profiles matching the launch are offered.

### Apply a macro folder

Use the copy icon beside a nonempty folder in **AHK scripts**, or right-click an account and choose **Apply macro folder**. Right-clicking a selected row keeps the other selected accounts checked. Pick a source folder, then check individual accounts or a group. Uncheck anyone to exclude. Search narrows group selection to matching rows. Use **Selected only** to review everyone before applying.

The source and accounts that already have the destination folder name are skipped. Change the destination name to make a separate copy. This is a one-time copy, so adding another group member later leaves their scripts unchanged. Copies share the same local files but have independent settings. They start disabled unless you choose **Keep enabled scripts on**. Check arguments for account-specific values before enabling copies.

On AHK scripts, select an account and switch on Stop all macros when this account closes to override individual exit preferences for its linked Roblox window. Stop account ends current and pending jobs for that account. Cancel queued only affects that account’s pending jobs. Stop all ends every managed job across accounts. These actions leave separately started scripts alone.

Select an account and use Add AHK. Choose a trusted local script and matching v1 or v2 interpreter. Review profiles at launch, or turn review off to run enabled matches automatically. The launch bar also offers one-time overrides. A place filter applies only to a known launch Place ID.

ram.cc waits for the linked client and optionally for a game join. Missing matches time out after three minutes. Timing follows the two-second watcher cycle. Stop a waiting or running profile from Session activity. Closing ram.cc stops managed interpreters.

Scripts run with your Windows privileges. Inspect each file and its includes. Re-save after script or interpreter changes. Arguments are stored in plain text. Each script receives RAM_ACCOUNT_ID, RAM_CLIENT_PID and RAM_PLACE_ID. Follow uses place 0. Global hotkeys affect other windows unless your script scopes them to the matching PID. The examples show an F8 tooltip only in the linked client.

## Rogue Lineage tools

Go to Rogue Lineage → Settings and select the account. Each new feature starts off. Only the selected linked game can use the companion. The existing counter reader remains independent. Turn all off disables these tools for this account and stops any run. Nothing binds F2 or F7.

* Hotbar → Find moves reads visible cards from the selected game. Click a card to correct the name or adjust timers and cast ranges. Cooldowns appear on the key tabs so the skill names stay visible. A shrinking line tracks the remaining time. Mint indicates M1 and amber indicates M2. With separate timers the two values can appear side by side. Zero means no timer. Timers are estimated from key presses and clicks, so a failed cast can still start a countdown.
* In Mana, enable a scale, live percentage or spell ranges. The automatic scale checks for existing red percentage labels when the game regains focus. Choose Off · use my own for a custom scale, or Always show ram.cc to override detection. The two cast ranges occupy separate rows beside the scale. The first time you turn on Mana overlay, live percentage is selected if no display is enabled. Focus the selected game with both rails visible. The reader waits for the HUD and retries after a resize. Use Find mana bar for a manual scan. The live percentage appears just above the bar. A dedicated thread samples a narrow strip and sends each changed whole percentage directly to the overlay. It always favors the latest reading. Actual rates depend on the display, Windows and game. The Mana page shows the most recent one-second sample rate and timing. Redraw time measures the app's work through painting and excludes monitor latency. Pick a scanned spell in game to see its ranges. Re-scan the hotbar after resizing. Use windowed mode if an exclusive fullscreen window hides the overlay.
* Automation requires both an enabled tool and Start. Every Set or Learn action gives you four seconds to focus the game and hover over a point. Day Farm requests focus for the selected window. Other modes give you four seconds to focus the game. Esc, a focus change, a moved or resized window, or stopping the companion cancels a run. Avoid using other macros at the same time. Start with one round. Check your game's rules before using automation.
* Snap Trainer uses a spell key and calibrated mana band. Narrow the band with Middle of range. The attempt count measures the input sequence. Optional sound matching checks the Windows playback mix locally for mana dings and cast sounds. Other audio can trigger it. No audio is saved.
* Alchemy / Smith supports named recipes, hotbar keys, inventory cards, per-step click counts and weapon re-selection. Appraise Sell requires an extra confirmation and clicks the final position twice. Sales can be irreversible. Check the item and positions. The image comparison only checks the learned location and can mistake similar cards.
* Day Farm starts from the Rogue Lineage menu. Use **Test Play** to find Play and wait for the HUD without using any items. Start runs the chair routine after the HUD loads. Keep your cursor unlocked. The Play position is optional and only used near a detected label. The helper retries only while the menu remains visible and stops if it cannot confirm the HUD. A completed round means the menu returned, not a verified day gain.
* **Automation → Find moves** scans the linked game once and refreshes the same move list used by Hotbar, chair and spell selectors. It leaves overlay settings unchanged.
* **Return to Menu** checks for a recognized single Bye and retries Menu on the linked client. Use it after an interruption. It never starts a visit or pays for an item.
* **Test NPC click** starts on the Play screen. It uses the chair, deselects it while seated, checks the shield and Menu, then tries one click on Xenyari. Choose the creature yourself and release the mouse. The test waits up to 35 seconds for the verified shop offer, selects Bye and tries Menu. It never pays. A chime after five seconds signals that the game still shows the HUD. The helper retries only on a visible Menu and waits for two sightings of Play. Check the result in Gacha.
* **Gacha** starts at Play and uses the Day Farm chair key and chair delay as soon as the in-game HUD and shield appear. Stand facing Xenyari before returning to the start screen. Keep the pointer unlocked. Use **Check NPC & shield** and **Read open inventory** first. Both are read-only.
* Enter a target such as Velo, choose a maximum number of rolls and approve the displayed silver cap for this run. Each purchase costs 250 silver. You choose the creature yourself every time. After Xenyari’s offer appears, the helper verifies the text, price, buttons, shield and balance before clicking Pay once. Manual payment is also available for a single roll. Only Test NPC click declines an offer. After payment, ram.cc checks for the single centered Bye on the scroll receipt, including a second check after the debit if the receipt arrived late. It tries Bye up to three times while the same receipt remains visible. Keep your pointer unlocked and release the mouse. If the receipt stays open, dismiss it yourself. Check your balance before trying again. If a paid offer stays open, the helper waits without charging again.
* Keep the inventory closed at the start. The helper toggles it with the backtick key and compares visible scroll cards and the hotbar before and after each confirmed debit. Hidden, stacked or misread items can prevent detection. It stops if it already sees your target, finds the requested scroll, reaches the budget, or cannot verify a result. Keep the inventory scrolled to the visible cards. The shield check pauses briefly while the inventory covers the character. The timer keeps running.
* If the chair hides Xenyari, the helper waits up to 35 seconds for you to open the shop. When Xenyari asks you to examine the previous scroll, ram.cc closes the single Bye and ends the visit without paying. With **Stay seated for days** enabled it uses the rest of the timer first. Check for a new day before starting again. **Return to Menu** also dismisses a recognized single Bye before trying Menu.
* **Stay seated for days** is on by default for regular Gacha. After the last verified roll in a visit, the helper stays seated until the early return time while watching the shield. This adds no time to the timer. It cannot guarantee a day gain. Switch it off per account for a prompt return. Tests and safety stops skip the wait.
* The Menu deadline is measured from Play, including loading time. The default is Day Farm’s 110 seconds minus a 30-second margin. Smaller saved margins are raised to 30 seconds for Gacha. Allow up to 24 seconds for retries, including the time to finish the prompt yourself. The helper reserves time for payment and inventory checks. If there is too little time for another roll after a confirmed result, it tries Menu, verifies Play, waits the Day Farm menu delay and starts another chair cycle with the remaining budget. A missing shield stops spending and triggers an early Menu attempt. Esc, loss of focus or a moved game window stops all input, including Menu. The helper cannot extend the shield or guarantee a timely return.
* Discord alerts are optional and use a session-only webhook. Snap Trainer sends progress every 250 attempts. Alchemy / Smith reports completion or an item mismatch. Day Farm reports every 30 minutes of seated waits. A separate switch allows Day Farm alerts to include a picture of the selected game, which can contain names and chat.

Settings, corrected labels and small monochrome inventory samples stay in this PC's WebView storage. Full scan frames are discarded after recognition. The helper is embedded, verified and unpacked on demand. Windows x64, .NET Framework 4.8 and an installed Windows OCR language are required. To test without game input, run the built ramcc.Assist.exe with --test or use --fixture followed by a local screenshot path. Run `node assist/recognition.test.ts` for move recognition checks.

## Update history

See the [change log](CHANGELOG.md) and [commit history](https://github.com/draxxb/ram.cc/commits/main/). Each published change is recorded in Git. The app never publishes local edits or personal files.

## Source build

This fork updates the Windows shell, React interface, local store, launch profiles, transfer and counter reader. See docs/BUILD.md for upstream prerequisites. Use Rust 1.100, Node 24 with npm and Windows build tools. From the app folder run npm ci and npm run build. Then run cargo build --locked --release -p ram-tauri from the source root. The output is target/release/ram-cc.exe. Rename it to ram.cc.exe when packaging.

The supplied build used Windows GNU x64 with MinGW-w64, release LTO off and 16 codegen units. GNU builds require the generated WebView2Loader.dll. The companion is expected at PlayerRollback/PlayerRollback.exe and verified against its supplied SHA-256 hash. Third-party executables and user data are excluded from the source archive.
