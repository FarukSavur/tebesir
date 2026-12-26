<div align="center">

<img src="simge/io.tebesir.Tebesir.svg" width="112" alt="Tebeşir icon">

# Tebeşir

**Draw on your screen, on top of any window. For Zorin OS and GNOME on X11.**

Arrows, shapes, text and notes, one shortcut away. Built with Rust and GTK4.

English | [Türkçe](README.tr.md)

<img src="docs/ekran-en.png" width="800" alt="Tebeşir's toolbar and drawings over a sample report: an arrow, a rectangle, highlighted text, a note and numbered markers">

</div>

*Tebeşir* (teh-beh-SHEER) is Turkish for "chalk".

## Features

- Opens with `Super+C`, over everything on your screen and across all monitors.
- **Pen, highlighter, line, arrow, rectangle, ellipse, text, notes, numbered markers
  and eraser.**
- **Screenshots** of the full screen or an area you select, drawings included.
- **Drawings stay** when you close it and are there when you open it again.
- **Mouse mode** lets you use the windows below while the drawings stay visible.
- Move any item, edit text with a double click, undo and redo.
- **Turkish and English** interface. It follows your system language: Turkish on
  Turkish systems, English everywhere else.

## Requirements

| | |
|---|---|
| Desktop | GNOME on an **X11** session |
| Libraries | GTK 4.14 or newer |
| Build tools | Rust 1.92 or newer, a C compiler, Python 3 |

On Wayland, Tebeşir covers a single monitor only and is untested.

## Install

**The easy way:** install [Farika](https://github.com/FarukSavur/farika), then click *Install*
next to Tebeşir. It also keeps Tebeşir up to date. No compiling needed.

### Build from source

1. Install the build dependencies:

   ```bash
   sudo apt install git build-essential pkg-config libgtk-4-dev
   ```

2. Install Rust from [rustup.rs](https://rustup.rs) if you do not have it.

3. Build and install Tebeşir. Do not use `sudo` here, it installs for your user only:

   ```bash
   git clone https://github.com/FarukSavur/tebesir.git
   cd tebesir
   ./kur.sh
   ```

The installer also adds the `Super+C` shortcut to GNOME. Press it to start drawing.

### Update

```bash
git pull
./kur.sh
```

Updating closes the running Tebeşir and clears the drawings on your screen.

### Uninstall

```bash
./kaldir.sh
```

## Usage

`Super+C` opens and closes the drawing. To quit the app and clear the drawings:

```bash
tebesir --kapat
```

Drawings are kept only while the app is running. They are not saved to disk.

To keep a picture of your drawings, take a screenshot. `T` captures the monitor under
the pointer. `A` lets you drag over an area: move it, resize it from its handles, then
press *Take screenshot* or `Enter`. The toolbar is left out of the picture.
Screenshots are saved to the `Screenshots` folder inside your Pictures folder and
copied to the clipboard. They need an X11 session.

The tool keys come from the Turkish names. Hover over a button to see its key.

| Key | Tool |
|---|---|
| `M` | Mouse: use the windows below while the drawings stay. `Super+C` returns to drawing |
| `V` | Select and move. Double click edits text |
| `K` / `F` | Pen / highlighter |
| `C` / `O` | Line / arrow |
| `D` / `E` | Rectangle / ellipse |
| `Y` / `N` | Text / note |
| `S` | Numbered marker |
| `X` | Eraser |

| Key | Action |
|---|---|
| `1`–`8` | Color |
| Mouse wheel | Thickness and text size |
| `B` | Fill shapes |
| `Shift` | Straight line, square, circle |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Undo / redo |
| `Delete` | Delete the selected item |
| `Ctrl+Delete` | Clear all |
| `T` | Take a screenshot of the full screen |
| `A` | Take a screenshot of an area. `Esc` cancels |
| `Esc` | Finish the text, then close |

## Development

```bash
cargo test
python3 -m unittest discover -s betik
```

Interface texts are written as `Metin("Turkish", "English")` pairs. The code and
its comments are in Turkish. Bug reports and pull requests are welcome in the
[issue tracker](https://github.com/FarukSavur/tebesir/issues).

## License

[MIT](LICENSE)
