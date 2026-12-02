# Herdr changelog

## [0.1.26] - 2026-12-02
<!-- spotlight -->

### New
- **A new default layout.** "Herdr" keeps spaces, agents and their helpers in one sidebar; tabs, Files and Changes share the top of the work area, and pane headers show the folder's git branch. There is no status row.
- **Layout options live in Settings > Look.** The default layout offers Pane gaps (off, 4, 8 or 12), what the sidebar button does, space marks as dots or letters, and whether helpers start folded; choices are saved per layout. Layout authors can declare options in JSON and change nodes by id, and mods read them with `layoutOptions()`.
- **Choose a WSL distro as This computer** on Windows. Settings → Machines lists installed distros; Restart moves herdr-core and the terminals into it while the app and its folder stay on Windows. Setup can install `hc` in the distro or continue without WSL, and switching environments releases the distro. (#872)
- **Bare Files and Changes panels.** A layout block sets `"bare": true` in `content.props` to drop the panel's frame and background and keep a 32 pt header.
- **Rounded pane frames and layout containers**, with `corners` on rows, columns and stacks. A single pane can hide its focus line.
- **Space letter marks:** spaces can show a colored square with their first letter or leading emoji instead of a dot, readable in the sidebar rail too.
- **Helper folds are remembered** across restarts, layouts can start helpers folded, and a helper that needs you always shows.
- **Settings are grouped into cards:** theme, size and fonts, Files, and the layout's own options.
- Pane header mods can match text to a program's background with `panes()[i].program_background`, including the pane's veil.

### Fixed
- **Tooltips close when you press the mouse.**
- **Narrow windows keep the tab and window controls visible.**
- **Dim text is easier to read in light themes.**
- **Saved layouts survive startup**, and automatic layout adoption stays consistent across screens.
- **Program backgrounds fill the space around pane borders** and reach pane headers; full-screen backgrounds extend into square panes, and short highlights stay out of terminal padding.
- **Typing is more reliable:** dead keys and IME composition work on Linux and Windows, tabs and Shift+Enter work in text fields, Ctrl+Delete deletes the next word, and double and triple click extend selections correctly.
- Wayland keeps middle-click paste when there is no primary selection, X11 keeps its input context across focus changes, and Linux reads the desktop's light or dark preference at startup.
- Shortcut labels use the same names everywhere, and a window with no space now says how to make one instead of only "No space open".

## [0.1.25] - 2026-11-28
<!-- spotlight -->

### New
- **Shift+click extends a terminal selection,** like in other terminals. (#1409, thanks @nathankim0)
- **Fade the panes you're not in.** A layout sets how much with `veil` on its pane frame. (#701, thanks @jaklimoff)
- **Bold text can have its own weight:** `font_weight_bold` in settings.json or a layout. (#1186, thanks @Rinai-R)
- **Resize and name your panes.** Add `pane.resize` to keys.json (for example on Ctrl+Alt+arrows), and rename panes from the pane menu or with `pane.rename`. (#1087, #1086, #1160, thanks @darkwebber and @abhijit-s)
- **Jump to an agent by its place in the list** with `agent.select`. (#1176, thanks @martintrifunov)
- **Send keys and inspect terminal text from mods and bindings:** `terminal.send_key` sends a key in keys.json syntax, `terminal.select` takes an exact `to` endpoint, `terminalRows` reads rows from an attached terminal view, and `AgentInfo.since` exposes when an agent's state last changed.
- Agents read your own notes in `AGENTS.local.md` in your Herdr folder, and Herdr never overwrites that file. (#1090, thanks @darkwebber)
- For mod authors, a lot more to build with:
  - Add entries to the command palette. (#1354, thanks @Mharlin)
  - Open the system file picker with `pickFiles`. (#1385, thanks @Srv-02)
  - Read and highlight what someone selects in a text view, and pause work while the window is hidden. (#1265, #1320, thanks @bkegley and @melnychuk)
  - Read where a list is scrolled, follow a drag outside its element, and handle the mouse's back and forward buttons. (#971, #523, #1142, thanks @jaklimoff, @bborn and @davonium)
  - Editors: switch soft wrap, set the tab width, color Markdown, and give back focus with `blur()`. (#1077, #1256, #1316, #1257, thanks @JinJieBeWater, @chasereyn and @Ituking)
  - Show HTML inside Markdown as plain text, get line and column for clicked file links, and color dividers on hover. (#1073, #1237, #1041, thanks @aetoskevin, @barnuri and @jlopezlira)

### Fixed
- **Files and Changes use far less CPU on big repositories.** They share one git scan, slow down when scans are expensive, and stop while the window isn't focused; open Files previews and tabs also pick up live font changes.
- **Agent tabs opened from + follow the running program** and show the shell again after it exits. (#1447)
- **Closing a tab no longer ends agents started with `--outlive-parent`,** or the spaces showing them.
- **Remove worktree stops the space's programs before it deletes the folder,** refuses a main checkout and tells you when a worktree is locked. (#1430)
- **The Files panel opens files on remote Windows machines again,** and bounds remote file preview reads safely.
- **Starting Herdr from a terminal with `herdr-app &` no longer freezes it.** (#1291, #1295, thanks @archit15singh)
- **Kitty graphics render at their placement offsets** and honor stacking order around cell backgrounds.
- On WSL and other desktops without a primary selection, middle-click pastes the clipboard again.
- The terminal find bar keeps match counts on a single line without wrapping.
- A zoomed tab unzooms when it's back to one pane. (#1424, thanks @jaklimoff)
- Ctrl/Cmd-clicking a file link with a line range or a `#L` anchor opens the file. (#1422, thanks @Ituking)
- A space name that starts with an emoji shows the whole emoji as its avatar, skin tones and flags included. (#1394, thanks @Srv-02)
- In the agents list, names keep emoji sequences at the start and the rail marks the agent you're on; the status bar says "1 agent", and Split down has its own icon. (#1141, #969, #982, #996, thanks @eatnows, @jaklimoff, @henrik and @nhat251)
- Agents start and show up under shells like nushell, NixOS wrappers stay first on PATH, and removed the built-in Swival, Empryo and BoldCreate entries reverted upstream. (#240, #686, thanks @gek0v)

## [0.1.24] - 2026-11-21
<!-- spotlight -->

### New
- **Mods can open the links you click.** A mod ships `link.js` exporting `handleLink(click)` and lists `link_handlers` rules (file or URL patterns) in `mod.json`; a layout's root `link_handlers` picks the mods and their order, and `herdr-app check` validates the rules and the export without running the module. Views of the same mod with the same props now share their `localStorage` values. (#1203)
- **New built-in programs.** Swival agents get their own icon and name and start from the + menu, and BoldCreate joins the list. (#947, #989, thanks @jedisct1 and @ValanArockiyaKiraswin-sf3952)

### Fixed
- **Toasts show their whole text,** growing to fit and scrolling when it is taller than the window. (#782, thanks @Danipulok)
- **The Files preview and the Changes diff follow `font_size`** and the layout's `font`, including wide characters and the line-number gutter. (#648, thanks @carun)
- **A peeked terminal's Keep button puts it in a space on its own machine.** (#1165, thanks @DeevsDeevs)
- Ctrl-click (Cmd-click on macOS) opens Cursor and VS Code remote links. (#998, thanks @martintrifunov)
- The command palette offers only the themes that fit the window's light or dark. (#1120, thanks @Fiyxxx)
- A kept sub-agent keeps its done status in the agents list, and a helper's done no longer pulls a working parent out of Working. (#1004, thanks @martintrifunov)
- An agent's own emoji stays in its name in the agents rail. (#1141, thanks @eatnows)
- A dialog's input keeps the keyboard when focus is restored. (#1089, thanks @darkwebber)
- Rename comes first in the pane menu, as in the tab and space menus. (#1160, thanks @abhijit-s)
- A bare repo kept in `<project>/.bare` is named after its project. (#1001, thanks @mfassaie)
- Removing a worktree that Git refuses keeps the space open.
- The Changes panel follows a space switch while the last folder is still loading.
- A mod or layout named with a dot no longer freezes the window.
- `pane.resize` no longer moves a pane that isn't on screen or whose machine's layout is unavailable.
- A paste to another machine's terminal says that it is still sending.
- Mod reloads stay responsive while a mod is reading a socket.

## [0.1.23] - 2026-11-16
<!-- spotlight -->

### New
- **Terminal text can be heavier or lighter, and cells wider or narrower.** `font_weight` (100-900, default 500) and `terminal_cell_width` (0.8-2, default 1) in settings.json or a layout; bold stays 700. (#332, #962, thanks @abhijit-s and @glappen)
- **New worktrees go where you choose.** `"worktrees": { "directory": "~/Developer/worktrees" }` in settings.json puts each checkout at `<directory>/<repo>/<branch>` on the space's machine, remote machines included. (#1011, thanks @SabotageAndi)
- **Copy on select is a setting.** `copy_on_select: false` keeps the selection visible and leaves the clipboard alone; Cmd+C / Ctrl+Shift+C still copies it, and Linux selections still set PRIMARY. (#656, thanks @martintrifunov)
- **Drag files and folders into a terminal.** Mods mark an element with `drag_paths()`; dropping pastes quoted paths, and local files dropped on another machine's terminal are copied there. (#320, thanks @youpele52)
- **A layout can blur the desktop behind the window.** Root-only `"window_blur": true` works on macOS, Windows and some Wayland compositors; transparent colors then show the desktop through frosted glass. (#702, thanks @jaklimoff)
- **New spaces and tabs can open without taking focus.** `focus: false` on `space.new` or `tab.new` keeps the shown space, its selected tab and the keyboard, and puts the new tab last in its space. (#602)
- **`tab.move` steps a tab left or right.** `by: -1` or `by: 1` wraps and skips settled tabs the way `tab.next` does. (#1040, thanks @sundarshahi)
- **A standard macOS menu bar.** Its menus run the same commands as keys.json, show the bound key, and follow rebinding; Cmd+M minimizes.
- **New built-in programs.** oh-my-pi (`omp`), and goose agents get their own icon and name and start from the + menu. (#730, #544, thanks @jespada)
- **Mods can do more:** read a terminal pane's scroll position with `panes().scroll`; guard startup work with `checking()` during a check; select terminal text from the keyboard with `terminal.select`, `adjust_selection` and `clear_selection`; read and replace a script editor's selection; hear a trackpad pinch with `on_pinch`; set the window title with `setWindowTitle()`; set a macOS Dock badge with `setBadge()`. (#1015, #1033, #923, #788, #681, #1027, thanks @enesbala5, @tjbtiller, @BernardMora, @c3nx and @danicrg)

### Fixed
- **Zooming a pane focuses it,** and the arrow keys still move between panes while one is zoomed. (#1058, thanks @jaklimoff)
- A failed git check keeps a space's last known repo; worktree folders for branch names with combining marks or non-ASCII characters stay distinct.
- Middle-click pastes the selection on Linux, does nothing on macOS, and pastes the clipboard on Windows; programs that capture the mouse still receive it.
- Scrolling the tab bar no longer races through tabs. (#812)
- **Mods recover instead of staying broken.** Invalid saved values fall back to defaults, failed loads recover when the script VMs are exhausted, and a window's mods move to a fresh VM before reloads exhaust it. (#760)
- Kitty placeholder images draw without seams between rows, and underlines draw in their style and color. (#984, thanks @CptnKirk)
- The spaces list keeps the active space in view. (#977, thanks @w4rc0n)
- On macOS, Edit > Copy and Paste act on the focused text field, and terminal selection follows keyboard focus.
- An update that cannot replace a file says why.
- Cursor starts and is recognized through its agent CLI. (#728, thanks @yankewei)
- A file dropped on another machine's terminal that cannot be sent now says why. (#811, thanks @sundarshahi)
- `hc` runs the core the app found when a mod or remote exec asks for it. (#825, thanks @sundarshahi)
- `tab.move` fails on a pane id instead of panicking. (#752, thanks @abhijit-s)
- Agents started from + with fish on macOS show their name and icon, not a shell. (#786)
- An agent title keeps its leading bracket. (#935, thanks @fryorcraken)
- The Herdr 98 mod's date and time dialog shows the UTC offset. (#940, thanks @renny-ren)
- An unnamed tab is named after its program. (#892)
- The Settings window never writes over a broken settings.json. (#411, thanks @abhijit-s)
- Agents launch through `sh` when the shell is unsupported, and Windows launches keep the resolved PowerShell path.
- A tab Herdr named follows its agent's session title. (#737, thanks @chasereyn)
- Long space names use the sidebar's width. (#865)
- An input's selection is painted in the theme's selection colour. (#768, thanks @martintrifunov)
- A virtual list's `scroll_to_bottom` lands on the last row it draws next. (#973, thanks @jaklimoff)

## [0.1.22] - 2026-11-12
<!-- spotlight -->

### New
- **Terminal rows are as tall as in Ghostty.** Herdr used to add about 15% extra space to every line, so the same font looked looser than in other terminals. Rows are now sized from the font itself, at every zoom and font size, glyphs sit in the middle of their cell, and more lines fit on screen. (#66, #881)
- **Terminal line height and scroll speed are yours to set.** Settings > Look adjusts both, and a layout can too with `terminal_line_height` (0.8–2) and `terminal_scroll_speed` (0.1–5); both default to 100%.
- **Select all in a terminal.** On macOS, Cmd+A selects the whole screen and its history, ready for Cmd+C; in vim and other alternate-screen programs it selects only that screen. Linux and Windows keep Ctrl+A for the shell, so bind `terminal.select_all` in keys.json if you want it there.
- **A layout can choose the mod that shows notifications:** `"toast": "<mod>"` in the layout. The shipped toast is unchanged. (#364, thanks @ngotchac)
- Add machine warns when a machine ends your programs after you disconnect, and gives you the `loginctl enable-linger` command to run there once.
- Mods can scroll a normal scroll area to one of its children: `ScrollHandle.new()`, `.track_scroll(handle)` and `handle.scroll_to_item(index)`.
- Mods: `watchFolder()` hands back a promise with `cancel()`, so a panel can let go of a folder it no longer shows, and `knownAgents()` now rejects when the check itself fails instead of calling every agent missing.

### Fixed
- **On macOS, files and screenshots can be dragged into a terminal.** Dropping a file from Finder works right after typing, and the floating screenshot thumbnail (Cmd+Shift+4) attaches to Claude Code and other programs. (#654, #709, thanks @EliaTogni and @rqres)
- **On macOS, the + menu no longer shows every agent as "not installed" right after login or a restart,** and `herdr-app check` works then too. When Herdr can't check, it says so instead of calling agents missing.
- **On macOS, reopen older terminals once.** Terminals opened before herdr-core 0.1.20 can still end when Herdr quits, and this update quits Herdr once. Once herdr-core is 0.1.20 or newer (Settings > Updates shows it), close and reopen those terminals, or restart your Mac, and they are safe from then on.
- **On Linux, Herdr opens on a fresh Ubuntu 26.04 or Fedora 45.** It no longer needs the X11 keyboard library on Wayland. (#839)
- **A terminal printing a lot of output no longer freezes the whole window.** (#748)
- **An agent you come back to leaves "done"** in the agents list.
- With many tabs, the tab bar scrolls to the active tab. (#802)
- Coming back to a terminal that another device (your phone) resized takes its size back when you click it or switch to its tab or space, not only when you type.
- The Spaces sidebar groups worktrees right away in large repositories (seconds before), a few git checks at a time rather than every space at once.
- The Open worktree dialog takes the keyboard after a slow first load. (#798, thanks @ilstar)
- Creating a worktree on this machine while a terminal on another machine is focused no longer fails and leaves the space out of the sidebar.
- Playing a GIF or other animated image in a terminal uses far less memory, and gives it back when the image leaves the screen. (#560)
- Settings: the font list stays inside the window, and Add machine shows login instructions you can copy.
- Layout terminal blocks stay in place when the connection to their terminal drops. (#761)
- Dragging a block that is squeezed very small no longer crashes Herdr.
- On Windows, clicking into an ssh or tmux terminal no longer sends a stray drag that changes its selection. (#759)
- Ctrl and Alt held during a mouse click or scroll, and Shift during a scroll, reach programs that track the mouse. Shift+click still selects text.
- The picker's earlier rows can be reached with the keyboard.
- The wide CJK space (U+3000) is drawn when the font has a glyph for it. (#777)
- A sub-agent on another machine shows under its parent in the agents list.
- A bottom pane header draws its divider above the header. (#712, thanks @Zihao-Qi)
- An agent's spinner after a title prefix no longer shows in its name. (#626, thanks @namastex888)
- An agent title that is a folder no longer replaces the tab's name. (#740, thanks @chasereyn)
- Clicking the "Esc" hint in a dialog closes it. (#690, thanks @VinhLe1410)
- Mod icons load when the mod folder is a link. (#427, thanks @ngotchac)
- The Changes diff keeps tab indentation. (#366, thanks @sundarshahi)
- From this version on, Herdr keeps space and tab details that a newer Herdr saved on the same machine, and saved files keep their permissions. (#729, #722, thanks @abhijit-s)
- On Windows, updates apply when Herdr was started from its install folder, file links with encoded characters open, and Add machine lists every host from a wildcard `Include`. (#673, #663, #672, thanks @sundarshahi)
- On KDE Plasma, the Herdr icon shows right after install. (#703, thanks @okurmustafa)
- A drag over one mod's panel no longer selects text in the panel beside it.
- Core updates that Herdr starts itself stay quiet while they run, and a failed update can be dismissed.

## [0.1.21] - 2026-11-09
<!-- spotlight -->


## [0.1.20] - 2026-11-05
<!-- spotlight -->

### Fixed
- CPU and memory read as two small meters with their numbers beside them, so how busy a machine is shows at a glance; a machine near its limit turns the bar orange, and red at 90%.


## [0.1.19] - 2026-11-05
<!-- spotlight -->

### New
- **CPU and memory on the sidebar.** Each machine in the Spaces list shows its CPU and memory under its name; with one machine only, the numbers sit on the right of the Spaces heading. A machine you're connected to reports its own, Linux or Windows.
- Mods and agents can read the same numbers with `hostStats({ on })`, cached so asking on a timer starts nothing.
- `exec` takes a `timeout` in milliseconds, up to 10 minutes, locally and on another machine. The Worktree mod uses it so `git worktree add` and `remove` on a large repository finish instead of giving up at 30 seconds.

### Fixed
- The sidebar rail's machines, spaces and their badges sit on one line each, centred. (#453, thanks @log4b)
- The changes list fills its panel and scrolls through every changed file. (#474, thanks @shadownrx)
- The command palette shows ⌘ only on macOS, not on Windows and Linux. (#478, thanks @JJLiebig)
- Long theme names stay inside their cards in the settings window. (#437, thanks @martintrifunov)
- The settings window's frame draws its rounded background. (#457, thanks @yankewei)
- The command palette keeps scrolling past its group titles. (#531, thanks @patrick-xin)
- An agent's toast names it from the programs table, so a program you renamed reads as you named it. (#530, thanks @thuanlm215)
- A click a program takes for itself ends Herdr's text selection, so a copy can't repeat it. (#369, thanks @sundarshahi)
- `herdr-app check` keeps a mod's shared state in memory and leaves `shared.json` untouched. (#516, thanks @JJLiebig)
- New spaces, tabs and splits retry in the machine's home when the inherited folder is gone, and keep their launch folder while a burst of them starts. (#511, thanks @JJLiebig)


## [0.1.18] - 2026-11-04
<!-- spotlight -->

### New
- **Find in a terminal.** Ctrl+Shift+F (Cmd+F on macOS) opens a find bar in the focused terminal and searches its screen and scrollback. Enter and Shift+Enter move between matches, Escape closes it, and each terminal keeps its own query. (#436)
- **Scroll a terminal's history with a thumb.** A slim scrollbar at the terminal pane's right edge shows where you are in the scrollback and drags to move through it. Turn it off with `pane_scrollbars` in settings.json. (#428)
- Mods and agents can scroll a terminal's history with `terminal.scroll {lines | pages | to}`.
- A key can bind a command with typed, named arguments: `{"command": "layout.resize", "args": {"id": "sidebar", "px": 240}}`.
- A `keys.json` you never edited gets the release's new shortcuts when you upgrade. Once you edit it, even whitespace, the whole file stays as yours and new defaults are left out.

### Fixed
- On Windows, links open in your default browser and editor instead of being handed to Explorer's own arguments.
- On Windows, plain rectangles and backgrounds draw with a small shader, so busy windows use less of the graphics card.
- A tab you don't see keeps its terminals at the size the panes will draw them, so switching back doesn't reflow. (#340)
- A program starts at the size and display it's shown with, so its first frame isn't laid out for another pane.
- On macOS, updating the core leaves a complete app bundle behind, and Herdr finds a core in its current or older bundle folder.
- On a remote Windows machine, agent checks and the Files panel work instead of failing without `sh`.
- The agents and worktree lists read the panes once per draw instead of once per row, so big windows stay responsive. (#484, #485, #486)
- Selected markdown text draws behind the letters instead of over them.
- A symbol too big for its terminal cell is scaled down instead of covering its neighbors.
- Find keeps working after the core reconnects, its highlights follow scrolling, a paste goes into the find field, and Escape reaches the program once the terminal has focus.


## [0.1.17] - 2026-11-03
<!-- spotlight -->

### Fixed
- A Nerd Font icon in a title, a space name or an agent row draws its icon instead of an empty box, whatever the window's font is.


## [0.1.16] - 2026-11-03
<!-- spotlight -->

### New
- **Ligatures in the terminal.** Set `font_ligatures` to true in settings.json for programming ligatures in fonts like JetBrains Mono and Fira Code. The cursor and selections break them, so every cell stays clear.
- **A menu for a file row.** Right-click a row in the Files panel: Copy path, and on this computer Open in File Explorer (Finder on macOS, File Manager on Linux), or Show/Reveal for a file.
- **The Files panel watches only what it shows.** A build in `target/`, an install in `node_modules/`, a folder you have collapsed, and a window behind another one no longer make it read anything; it follows the folders you open and the checkout's git directory.

### Fixed
- A pane's program starts at the size it is shown at, so a full-screen program's first frame is not laid out for a smaller pane.
- Ctrl-[, Ctrl-I, Ctrl-M, Ctrl-minus and Ctrl-underscore reach a program the way it expects, whether or not it asked for modifyOtherKeys.
- The Files panel lists a Windows machine's folders: where there is no `sh`, it asks PowerShell instead of showing "cannot start sh".
- Git A/M/D marks appear in a folder that is a subdirectory of a checkout.
- Next and previous space follow the order the sidebar shows, including its machine groups.
- A space you drag stays where you put it, even while another machine is still connecting.
- A pane's focus ring hides while a dialog or a floating window has the keyboard.
- Dragging a selection out of a terminal ends it before what you release over acts on it.
- On Windows, a character the font lacks falls back to another font instead of a blank box.
- On a dark Linux desktop the window no longer opens with a light frame first.
- On Wayland, a second seat no longer takes input from the first.
- The keys dialog closes with the key that opened it, and on Linux Ctrl+? opens it.
- A window with no spaces takes the keyboard on startup.
- Mods see the window lose and regain focus. (#350)
- On Windows, installing over an older build no longer leaves a stale Herdr row in Settings → Apps.


## [0.1.15] - 2026-11-02

### New
- dsh-tui agents show their own icon and name, and start from the new agent menu. (#335, thanks @tsonglew)

### Fixed
- The command palette scrolls smoothly, from a wheel and a touchpad. (#348, thanks @patrick-xin)
- Add a machine lists the hosts in the files `~/.ssh/config` includes. (#328, thanks @ashrodan)
- Braille graphs like btop's are spaced evenly across their rows. (#351, thanks @leoscricca)
- A copy key reaches the program when nothing is selected. (#319, thanks @sllrs)
- An empty bitmap glyph in a font no longer crashes the window. (#316, thanks @ruilopesm)


## [0.1.14] - 2026-11-02

### New
- On Windows, a double-click installer (`herdr-app-windows-x86_64-setup.exe`) installs Herdr without a script: it puts the app in the same place, adds it to your PATH and the Start menu, and uninstalls from Settings → Apps. The PowerShell installer writes the same thing, so either one updates the other.


## [0.1.13] - 2026-11-02

### New
- Mods can take the keyboard: a mod whose `mod.json` says `"focusable": true` gets it when `pane.go` moves onto a copy, handles its own keys, and hands it back when you leave. (#283, thanks @Osc100)
- The sidebar reconnects a machine that was rebuilt or replaced, and keeps a failed attempt to retry instead of starting over.
- Update notes show only what applies to your operating system.
- Pig agents show their own icon and name, and start from the new agent menu. (#299, thanks @balcsida)

### Fixed
- Emoji draw in color: COLRv1 emoji render, and a color glyph with nothing in it falls back to its outline instead of vanishing.
- Emoji that ask for a wide, colored form draw wide and in color. (#287, thanks @occultsound)
- Nerd font icons use the terminal font you chose.
- Braille patterns draw as cell-sized sprites, in line with the text around them.
- Programs that ask for the terminal size get it right when in-band resizing is on.
- Mods no longer redraw when something unrelated to them changes, and update notes are read once.
- Virtual lists and drawn paths follow the window zoom. (#296, thanks @Calonca)
- The Files panel opens a directory link as a folder, loading its contents only when you expand it. (#301, thanks @azaeldrm)
- The Files panel marks the files inside a new folder. (#309, thanks @Nagell)
- A new tab with no space open starts a space instead of failing. (#303, thanks @sundarshahi)
- Moving focus back into a column split lands on its top pane. (#304, thanks @sundarshahi)
- A new space is created on the machine you're working in.
- The agents sidebar shows an unnamed tab's terminal title, not its tab number. (#281, thanks @sundarshahi)
- Grok Build shows its own icon. (#293, thanks @Zynoo71)
- A malformed target id is refused before it closes the work that's open. (#297, thanks @chanyang721)
- On macOS, programs in Herdr terminals can ask the system to control other apps. (#252)
- On macOS, terminal programs can use the microphone and camera. (#137, thanks @shivanandasai-altir)


## [0.1.12] - 2026-11-01

### New
- An OpenCode usage window (`ctrl-alt-u`) shows the OpenCode Go plan's 5-hour, weekly and monthly windows with their reset countdowns. It reads a Go key from the local `opencode` server and sends only that key, to `opencode.ai`; nothing is written down. On the status bar the same numbers appear when `shared.json` has `"opencode-usage": true`.
- A file dragged from the Files panel into a terminal pastes its path there.
- A click in the Files panel opens the file in a tab of its own; Markdown opens in Obsidian when one of its vaults holds it.
- Pinned and seen agents follow you between Herdr clients: the terminal carries them, so another window shows the same pins.
- On macOS, Settings → Keyboard chooses what Option does, and `"left"` / `"right"` makes only that one act as Alt.

### Fixed
- The Files panel reads folders natively, so non-ASCII names stay right and folders open at once.
- A Files viewer tab shows the file, not the browser.
- Mod pictures and icons update when their file is saved.
- Horizontal scrolling reaches programs that track the mouse, like nvim and tmux.
- Rounded corners are drawn as arcs and dashed box lines as dashes. (#255)
- On Windows, Escape stays separate in win32 input mode. (#162)
- Ctrl+Insert and Shift+Insert copy and paste in terminals. (#258)
- A remote machine's login shell is loaded when checking for and launching agents, so its PATH has the tools set up there. (#262)
- On Linux, folder watching skips Git-ignored trees and lets go of very large ones; the Files panel falls back to its timer.
- The + menu shows the last known agents while it checks again. (#251)
- The sidebar header lines up with the sidebar in full screen on macOS. (#261)
- On Windows, install.sh in Git Bash points at the PowerShell installer. (#238)


## [0.1.11] - 2026-10-31

### Fixed
- The window no longer freezes or spikes the CPU for seconds at a time while mods run.
- Programs get the new colors right away when you change the theme or switch light and dark. (#122, thanks @geoqiao)
- On macOS, Vietnamese input methods like OpenKey, DauKey and Gõ Nhanh type in terminals. (#230, thanks @emizuki)
- Links a program breaks across lines open with Cmd+click. (thanks @pdeveltere)
- Editing the theme you're using repaints the window. (thanks @shawnyeager)
- Mod tooltips show in embedded windows. (thanks @ruilopesm)
- Opening the palette or a popup again closes it instead of stacking another. (#151, thanks @ruttybob)
- The status bar shows your real palette key. (#150, thanks @ruttybob)
- The Go-to popup keeps the selected row in view. (#152, thanks @ruttybob)
- No empty strip under the agents list in a wide sidebar. (thanks @kaofelix)
- A failed update check no longer says "Up to date". (#186, thanks @weichieh0204)


## [0.1.10] - 2026-10-30

### Fixed
- Images that Claude Code, yazi and other programs draw with kitty placeholders show up instead of rows of boxes. (#110)
- Images are the right size and sharp on Retina and other HiDPI screens. (#70, thanks @wpdmitry)
- Hover effects work in Claude Code and other programs that track the mouse.
- A drag that starts in another pane no longer reaches nvim or tmux, and a drag inside one keeps working when you let go outside it.
- Dragging a selection past the top or bottom of a terminal scrolls it.
- Closing a tab or space no longer brings its terminals back as unnamed tabs for a moment. (#108)
- The + menu starts agents with 1 to 9 while it's open, and shows your own shortcuts. (#102, #133, thanks @notHuman9504)
- Add a machine lists every host in your SSH config and shows the install prompt on top. (#95)
- Your own alert sounds play, and sound changes apply without a restart.
- A layout block that shows the focused agent stays in your layout when that agent ends.
- The Files panel keeps your open folders and preview when you switch spaces. (#86, thanks @ruilopesm)
- Dragging a space in the sidebar shows where it will land. (#114, thanks @takahashi-seiryu)
- Long agent titles cut off before the pin and the time. (#127, thanks @rashim2104)
- The + above Spaces lines up with the sidebar button. (#121, thanks @weskor)
- On macOS, a slow mouse wheel scrolls terminals. (#80, thanks @juanibiapina)
- On macOS, Cmd+V pastes copied files and screenshots into agents. (#105, thanks @WesleyBLDC)
- On macOS, Cmd+Shift+[ and ] switch tabs, and other Shift+punctuation shortcuts work.
- On macOS, Option types [ ] { } on ABC-QWERTZ and ABC-AZERTY.
- On macOS, Vietnamese Telex and other input methods compose. (#93)
- On macOS, keys typed with Fn held, like Fn+Esc for a backtick, reach terminals.
- On macOS, agents started from the + menu load your login setup, like Homebrew's PATH.
- On Windows, Ctrl+V pastes text, like Windows Terminal.
- On Windows, the Files panel opens folders with spaces or parentheses in their path. (#130)
- On Windows, the window buttons line up and stay crisp at every display scale.
- On Linux, Chinese typed through fcitx or ibus on X11 comes out right. (#97)
- On Linux, accent keys no longer type a stray character first. (#87, thanks @ruilopesm)
- On Linux, right-clicking a tab no longer opens the window manager's menu too. (#79, thanks @dev-gvs)
- `terminal.open` with a command starts in the folder you give it.
- `herdr-app check` no longer crashes on mods with scrolling lists or layout animations.


## [0.1.9] - 2026-10-30

### Fixed
- On macOS, updates keep Herdr's Apple signature again, so macOS stops forgetting the permissions you gave Herdr.
- Herdr no longer uses CPU in the background when the Changes or Files panel is open in a git repo.
- Mods use less CPU while they wait for work.


## [0.1.8] - 2026-10-30

### New
- **Option works as Alt on macOS.** Claude Code's Option shortcuts work, automatically on US keyboards. Change it with `option_as_alt` in settings.json.
- **Programs can copy to your clipboard,** also from other machines. Pi's or Claude Code's own mouse selection lands on your clipboard.
- **Your own commands in the + menu.** Entries in programs.json show up, shell functions included.

### Fixed
- Accent keys work on macOS and with ibus on Linux, and Caps Lock types capitals on macOS.
- @, [ and friends type on Slovenian, German and other Mac layouts in every program.
- Terminal colors show exactly as programs set them, so powerline prompts look right.
- Double-click selects a word, triple-click a line.
- Agents start from the + menu under fish, and one that fails at launch says why.
- On macOS, the window buttons stay clear of a narrow sidebar and the tabs.
- You can type a commit message in the Changes panel.
- Spaces named with emoji or accents work everywhere.
- The font list in Settings scrolls on its own.
- A downloaded update installs at the next start, even after a crash.


## [0.1.7] - 2026-10-29

### Fixed
- Herdr no longer freezes when a terminal shows an older Nerd Font icon it has no picture for, like some powerlevel10k battery icons. It draws them as text instead.


## [0.1.6] - 2026-10-29

### New
- **Coming from herdr?** The welcome says what carries over and gives you one line for your agent to bring your keybinds and settings across. Open it again with Show the welcome again in the command palette.
- **Updates at a glance.** Settings → Updates shows the app and the core on one row each, with What's new a click away.
- **herdr-core updates with Herdr.** After Herdr updates, its core moves to the latest version too. Your terminals keep running.
- **Screenshots in feedback.** Drop images straight onto the feedback form.

### Fixed
- Paste and copy in a peek go to the terminal you're peeking at, not the agent behind it.
- Scroll back through thousands of lines instead of a few hundred.
- Mod data, like topics and colors, can't get lost if Herdr closes in the middle of saving.
- Commands with an argument they don't know say so instead of acting on the current terminal.
- On Windows, file links at the end of a sentence open the right file.


## [0.1.5] - 2026-10-27
<!-- spotlight -->

### New
- **Drag panes where you want them.** Hover the top of a pane and grab the dots. Drop it on another pane to swap them, or near an edge to put it beside. A highlight shows where it lands.
  ![Dragging a pane beside another](https://media.herdr.dev/0.1.5/pane-drag.webp)
- **Ctrl-click a terminal to peek at it.** When an agent mentions another terminal, like t2, Ctrl-click (Cmd on macOS) its address to see it over your tab. Go to jumps there.
  ![Peeking at a terminal an agent mentioned](https://media.herdr.dev/0.1.5/peek.webp)
- **Agents can see the window.** `herdr-app shot` saves a picture of Herdr as it looks right now, so an agent building a mod can check its work. `herdr-app --skill` and `hc --skill` teach an agent the rest.
- **What changed, after every update.** Release notes like these, in Settings → Updates, including versions you skipped.

### Fixed
- nvim and other full-screen programs redraw right after you resize their pane.
- On Windows, AltGr and accent keys type the right characters, and Shift+Enter adds a new line in Claude Code.
- On Windows, new terminals start in PowerShell 7 when you have it, and Herdr follows their folder.
- On macOS, Herdr keeps the permissions you gave it across updates.
- Short menus open next to the pointer instead of near the top of the window.
- Removing a worktree asks once, then removes it.
- Mods can fetch from the web, know their size, and clean up when they close.


## [0.1.4] - 2026-10-23
<!-- spotlight -->

### New
- **See the agents that need you first.** Pick Priority beside the Agents title: agents waiting on you, then the ones that just finished, then the ones still working. Grouped by space is still there.
- **Pin the ones you're watching.** Hover an agent and click the pin. Pinned agents stay on top in both views until they end.
- **Fold what you don't need.** Click a space or section header to fold it; the header still shows how many agents are inside.

### Fixed
- Temporary agent sandboxes stay out of your spaces and machine lists.
- The agents list keeps its place when you scroll.
- An agent you're in moves to its new section right away.
- A pane closes when its terminal finishes instead of showing “has finished”.
- On macOS, the red close button hides Herdr instead of leaving it without a window.
- Mods reload cleanly when you save them, and tell you when a save didn't load.
