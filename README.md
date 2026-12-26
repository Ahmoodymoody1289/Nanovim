# NanoVim 🦀

> A minimal terminal text editor written in Rust.

NanoVim is a small, lightweight text editor built from scratch in Rust.
It started as a learning project while working through [The Rust Programming Language](https://doc.rust-lang.org/book/), and is gradually growing into a usable terminal editor.

## ✨ Features

* 📂 Open and save text files
* 📝 Insert and delete text
* ↵ Insert new lines with `Enter`
* 🧭 Navigate using the arrow keys
* 📜 Scroll through larger files
* 💾 Save manually with `Ctrl + S`
* 💾 Automatically save when exiting
* ↩ Undo and redo edits
* 🔎 Search for text and jump between matches
* 🔢 Toggle line numbers
* 📂 Open another file without restarting
* ❔ Built-in keyboard help
* ✨ Colored title and status bars, current-line marker, and live cursor position
* 🎨 Syntax highlighting for Python, Rust, C, C++, and C#

## 📦 Installation

### Prerequisites

* [Rust](https://www.rust-lang.org/tools/install) and Cargo
* Linux, macOS, or Windows

### Clone the repository

```bash
git clone https://github.com/Ahmoodymoody1289/Nanovim.git
cd Nanovim
```

### Linux and macOS

Run the shell installer from the repository:

```bash
chmod +x install.sh
./install.sh
```

The installer builds NanoVim in release mode and copies it to `~/.local/bin/navi`.
If your shell cannot find `navi`, add `~/.local/bin` to your `PATH`:

```bash
export PATH="$HOME/.local/bin:$PATH"
```

Put that line in `~/.bashrc` or `~/.zshrc` to keep it for future terminals.

### Windows (PowerShell)

Open PowerShell in the cloned repository and run:

```powershell
Set-ExecutionPolicy -Scope Process Bypass
.\install.ps1
```

The PowerShell installer builds NanoVim in release mode and installs `navi.exe` to:

```text
%LOCALAPPDATA%\Programs\NanoVim
```

It adds that directory to your user `PATH`. Reopen existing terminals after installation.

### Run without installing

From the repository directory, run:

```bash
cargo run -- filename.txt
```

## 🚀 Usage

```bash
navi <path/to/file>
```

For example:

```bash
navi ~/Documents/notes.txt
```

## ⌨️ Keyboard Controls

| Key          | Action                                      |
| ------------ | ------------------------------------------- |
| `Arrow Keys` | Move / scroll                               |
| `Ctrl + S`   | Save the current file                       |
| `Ctrl + Z`   | Undo the last edit                           |
| `Ctrl + Y`   | Redo the last undone edit                    |
| `Ctrl + F`   | Search; type text and press `Enter`          |
| `F3`         | Find the next match                          |
| `Ctrl + O`   | Open another file (saves the current file)   |
| `Ctrl + L`   | Toggle line numbers                          |
| `F1`         | Show keyboard help                           |
| `Esc`        | Exit NanoVim or cancel a prompt              |

Press any key to close the help screen. If no filename is passed when starting
NanoVim, it asks for one before opening the editor.

## 🛠️ Development

Clone the repository and build it with Cargo:

```bash
git clone https://github.com/Ahmoodymoody1289/Nanovim.git
cd Nanovim
cargo build
```

To run the editor during development:

```bash
cargo run -- filename.txt
```

The Cargo package is named `nanovim`; the installed command-line executable is `navi`.

## 🆕 Changes

### Latest update

* Renamed the installed command from `nvim` to `navi` to avoid conflicting with Neovim.
* Kept the Cargo package and compiled binary name as `nanovim`.
* Added a cross-platform `install.sh` for Linux and macOS.
* Added `install.ps1` for native Windows PowerShell installation.
* Installers build the release binary and install it as `navi` (or `navi.exe` on Windows).
* The Windows installer adds its install directory to the user's `PATH`; Linux/macOS users are shown how to add `~/.local/bin` if needed.
* Added syntax highlighting for Python, Rust, C, C++, and C#.
* Added undo/redo, text search, toggleable line numbers, in-editor file opening,
  and a keyboard help screen.

## 🗺️ Roadmap

NanoVim is still an early-stage project. Planned improvements may include:

* [ ] Better text editing
* [ ] More keyboard commands
* [ ] Improved file handling
* [ ] More robust error handling
* [ ] Search and replace
* [ ] Additional editor features

## 📚 Learning

NanoVim was originally created as a way to learn Rust while following [The Rust Programming Language](https://doc.rust-lang.org/book/).

The project will continue evolving as I learn more Rust.

## 📄 License

NanoVim is licensed under the GNU General Public License v3.0 or later. See [`LICENSE`](LICENSE) for details.
