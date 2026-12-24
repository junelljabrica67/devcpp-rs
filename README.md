# DevCpp-RS

A lightweight C/C++ IDE for Linux, written in Rust.

DevCpp-RS recreates the classic **Dev-C++ 5.11** experience (same layout, same toolbar, same `.dev` project files) on top of your system's **GCC** and **GDB**. It uses about 40 MB of memory for normal source files and no CPU while idle.

![DevCpp-RS main window with a project open](screenshots/main-window.png)

<p>
  <img src="screenshots/completion.png" width="49%" alt="Code completion for #include headers">
  <img src="screenshots/compile-errors.png" width="49%" alt="Compile errors marked on the offending lines">
</p>

## Features

**Editing**
- Closeable tabs, syntax highlighting, find/replace, find in files, incremental search, go to line/function
- Code completion (automatic or `Ctrl+Space`) with signatures, descriptions, preprocessor directives and standard `#include` headers
- Auto-close and skip-over for brackets, quotes, parentheses and `#include <>`
- Matching-bracket highlight, indentation guides, optional visible whitespace/tab characters
- Clickable code folding for `{ ... }` blocks (Edit menu or `Ctrl+Shift+[` to toggle, `Ctrl+Shift+0` / `Ctrl+Shift+9` for all)
- Snippets, custom completion items, AStyle formatting
- Split / "other view" editing, full screen, recent files, TODO list

**Build and run**
- Compile, run, rebuild and syntax-check the current file
- Projects (`.dev`) with project templates, a class wizard, MSVC project import and Makefile preview/export
- Compile errors are marked on the line/token, the tab and the gutter. Click one to jump to it
- Abort a running compilation at any time
- 6 compiler profiles with detailed C/C++/linker flags
- gprof profiling

**Debugging (GDB)**
- Breakpoints, step, continue, watches
- The debugger runs in a terminal window, so your program gets a proper controlling TTY

| Key | Action |
|---|---|
| `F4` | Toggle breakpoint |
| `F5` | Start / continue |
| `F6` | Stop |
| `F7` | Next line |
| `F8` | Step into |
| `F9` | Compile |
| `F11` | Compile & run |
| `F12` | Rebuild all |
| `Ctrl+F9` | Syntax check current file |

All shortcuts can be rebound.

**Navigation and tools**
- Class browser and globals list (a simple scan, so unusual code may be missed)
- Swap header/source, file properties, package manager, custom tools, HTML export, printing through the web browser

## Install

Download the latest `DevCpp-*-x86_64.AppImage` from the [Releases](../../releases) page, then run:

```sh
chmod +x DevCpp-*-x86_64.AppImage
./DevCpp-*-x86_64.AppImage                 # or pass a project / file: ... project.dev  file.cpp
```

You also need a compiler and debugger installed.

| Distro | Command |
|---|---|
| Manjaro / Arch | `sudo pacman -S --needed gcc gdb gtk3 xterm astyle` |
| Debian / Ubuntu | `sudo apt install build-essential gdb xterm astyle` |

## Build from source

Install Rust (`sudo pacman -S rust`, or [rustup.rs](https://rustup.rs)), then:

```sh
cargo run --release     # build and run
./package.sh            # build the AppImage into release/ (downloads linuxdeploy on first run)
cargo test              # run the tests
```

Pass `--verbose` to the program for a debug log.

## Customizing

### Editor Options

Every tab shows a live preview that updates as you change settings.

- **General**: indent, caret, right margin, tabs, current line
- **Fonts**: editor and gutter fonts
- **Colors**: syntax colors plus editor colors (line numbers, selection, breakpoints, error line, active breakpoint, matching bracket, indent guide, hidden characters), bold/italic/underline styles, themes and a file-type filter
- **Snippets**
- **Completion**: behavior, custom items, symbol completion, auto-closing pairs
- **Autocomplete**: popup colors and font, per-kind colors (function, variable, keyword, class/struct, macro), trigger prefix length, delay, visible item limit, case sensitivity, Tab/Enter acceptance
- **Tabs**: tab-bar, active/inactive/hover colors, indicator color/position/thickness (1-6 px), modified indicator, close button colors and visibility

**Custom completion items** can be added, edited, reordered and removed. Each has a label, the text to insert (`$0` marks where the caret lands), a description and a kind (keyword, function/method, type, identifier, directive, header or macro). The kind sets its color and icon. Custom items override built-in ones and can be context-specific.

**Matching** ranks exact, prefix and (optionally) fuzzy subsequence matches. You can tune the minimum prefix length, popup item limit and how much detail is shown.

### Colors and opacity

Color swatches open a reusable color picker with:

- RGB/HSV sliders with numeric values and an **A** (opacity) slider
- a synced hex field that accepts `#RRGGBB` (keeps the current opacity) or `#RRGGBBAA`
- an old/new comparison and live preview
- a persistent palette of 16 custom colors (opacity included)

Translucent colors appear over a checkerboard. Fully opaque colors are saved as plain six-digit hex, so older settings files load unchanged.

### Themes

The editor palette, Autocomplete and Tabs colors, font, behavior and geometry are stored together as one JSON theme. In Editor Options use **Save theme as...**, **Load theme** or **Reset to defaults**. The default is a dark theme that matches Dev-C++ 5.11.

### Environment Options

General (backups, minimize on run, pause console, recent files, tab location, theme, UI font, project auto-open, progress window), Directories, External Programs and File Associations.

### Where settings are stored

| File | Contents |
|---|---|
| `~/.config/devcpp-rs/settings` | Environment and editor settings |
| `~/.config/devcpp-rs/theme.json` | Theme |

## Behavior notes

- Closing a modified file or project asks to save. Cancelling the prompt, or a failed save, cancels the close.
- Quitting stops running builds, programs and debugger sessions, including their child processes.

## Not included

- Windows resource files, translations and help pages
- A pause button: **Stop** ends a debug session, but you cannot pause a program that is already running

## License and credits

Created by [junell](https://github.com/junelljabrica67). Developed with the assistance of [Deepseek 4.1](https://opencode.ai).

DevCpp-RS is free software under the GNU General Public License, version 2 or (at your option) any later version. See [LICENSE](LICENSE).

It is a Linux re-implementation inspired by Dev-C++ 5.11 by Bloodshed Software and Orwell, and it reuses that program's toolbar icons and file formats (`.dev` projects). See [COPYING.txt](COPYING.txt) for the original notice. DevCpp-RS is an independent project and is not affiliated with or endorsed by the Dev-C++ authors.
