# DevCpp-RS

A lightweight C/C++ IDE for Linux, written in Rust. It is inspired by the classic Dev-C++ 5.11: same familiar layout and toolbar, running on top of your system's GCC and GDB.

Small and quick: about 40 MB of memory for normal source files, and no CPU use while idle.

## Install

Download the latest `DevCpp-*-x86_64.AppImage` from the Releases page, then:

    chmod +x DevCpp-*-x86_64.AppImage
    ./DevCpp-*-x86_64.AppImage              # or: ... project.dev / file.cpp

You need a compiler and debugger installed. On Manjaro/Arch:

    sudo pacman -S --needed gcc gdb gtk3 xterm astyle

On Debian/Ubuntu: `sudo apt install build-essential gdb xterm astyle`.

## Build from source

Install Rust (`sudo pacman -S rust`, or https://rustup.rs), then:

    cargo run --release          # build and run
    ./package.sh                 # build the AppImage into release/ (downloads linuxdeploy on first run)

Run the tests with `cargo test`. Pass `--verbose` to the program for a debug log.

## License and credits

DevCpp-RS is free software under the GNU General Public License, version 2 or (at your option) any later version. See [LICENSE](LICENSE).

It is a Linux re-implementation inspired by Dev-C++ 5.11 by Bloodshed Software and Orwell, and it reuses that program's toolbar icons and file formats (`.dev` projects). See [COPYING.txt](COPYING.txt) for the original notice. DevCpp-RS is an independent project and is not affiliated with or endorsed by the Dev-C++ authors.

## Works
Closeable tabs, syntax highlighting, open/save, find/replace, find in files, incremental search, goto line/function.
Code completion (automatic and Ctrl+Space) with signatures and short descriptions, plus preprocessor directives and standard `#include` headers; brackets, quotes, parens and include `<>` auto-close and skip over closing characters. Completion matching ranks exact, prefix and (optionally) fuzzy subsequence matches and can be tuned for minimum prefix length, popup item limit and detail display. Custom completion items can be added, edited, reordered and removed; each has a label, insertion text where `$0` marks the caret position (an empty insert falls back to the label), a description and a kind (keyword, function/method, type/class/struct/enum, identifier, directive/preprocessor, header) that sets its color and icon. Custom items override built-in labels and can be context-specific. Matching brackets show the classic red gutter connector with a fold marker on the opening line; indentation levels show vertical alignment guides, and hidden whitespace/tab characters can be shown from Editor Options.
Projects (.dev), compile/run/rebuild, syntax checking, parameters, Makefile preview/export.
Compile errors are highlighted on the offending line/token and in the tab/gutter; click errors to jump.
Debugger (gdb): F4 breakpoint, F5 start/continue, F6 stop, F7 next line, F8 step into, watches.
The debugger runs inside a terminal window so the debugged program has a proper controlling TTY.
Class browser and (globals) list (a simple scan, so unusual code may be missed).
Recent files, TODO list, swap header/source, properties, full screen, toolbar/statusbar toggles.
AStyle formatting, gprof profiling, and printing through the web browser.
Compiler options (General/Settings/Directories/Programs), detailed C/C++/linker flags, and 6 compiler profiles.
Project templates, class wizard, import from MSVC projects, HTML export, package manager, custom tools, rebindable shortcuts.
Editor Options: General (indent, caret, right margin, tabs, current line), Fonts (editor/gutter fonts), Colors (syntax and editor chrome colors including line numbers, selection, breakpoints, error line, active breakpoint, matching bracket, indent guide and hidden characters; bold/italic/underline styles, themes, file-type filter), Snippets, Completion (Code Completion behavior, Custom Items with a live completion preview, Symbol Completion, and auto-closing pairs), Autocomplete, Tabs, and Autosave. Every Editor Options tab shows a live preview generated from the current settings, fonts, colors and custom items, and previews update as settings change. Themes restyle syntax elements while preserving customized editor chrome colors; older settings files without the new options load with defaults.

Color swatches (right margin, current line, and the Autocomplete/Tabs colors) open a reusable custom color picker with live preview, RGB/HSV sliders with numeric values, a synced `#RRGGBB` field, old/new comparison, and a persisted 16-slot custom-color palette. The Autocomplete tab configures popup background/border/text, selected item, matched-character highlight, per-kind colors (function, variable, keyword, class/struct, macro), popup font family/size, enable/disable, trigger prefix length, delay, visible item limit, case sensitivity, and Tab/Enter acceptance, with a live popup preview that updates the real popup immediately. The Tabs tab configures tab-bar, active/inactive/hover tab colors, indicator color/position/thickness (1-6 px), modified indicator, close button normal/hover colors, and close-button visibility, also with a live preview. Custom completion items also support a macro kind.

Theme settings (the editor palette plus all Autocomplete and Tabs colors, font, behavior and geometry) live in `~/.config/devcpp-rs/theme.json` as a single JSON file. Use Save theme as..., Load theme, and Reset to defaults in Editor Options to manage it; the shipped default is a dark theme matching Dev-C++ 5.11.
Environment Options: General (backups, minimize on run, pause console, recent files, tab location, theme, UI font, project auto-open, progress window), Directories, External Programs, and File Associations.
Settings persist in `~/.config/devcpp-rs/settings` plus `~/.config/devcpp-rs/theme.json`. Older settings files and v7 settings remain compatible; if `theme.json` is absent, the legacy symbol-completion keys seed the new Autocomplete behavior.
Closing a modified file or project prompts to save; cancelling the prompt or a failed save aborts the close. Running compilations can be cancelled with Abort Compilation, and closing the application stops running builds, programs, and debugger sessions (including their child processes) cleanly.
Print setup, floating project/report panels, other view/split editing, and window list. Dialogs and tool windows include a close button in the title bar.

## Not included
Windows resource files, translations, and help pages.
Stop ends a debug session; there is no pause button for a program that is already running.

## Color opacity

Every color picker now has an **A** (opacity) slider next to R/G/B and works in both RGB and HSV mode. The hex field accepts `#RRGGBB` (keeps the current opacity) or `#RRGGBBAA`. Translucent colors show a checkerboard behind them in swatches and previews, and the 16 custom color slots store opacity too. Fully opaque colors are still saved as plain six-digit hex, so older settings files load unchanged; translucent ones are saved with eight digits.
