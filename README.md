<img src="grandfetch_icon.svg" width="180">

# Grandfetch


**Grandfetch 0.3.0** is a customizable, Rust-based system-information tool for Linux, Windows, and macOS, with best-effort support for the BSD family. It prints system information in the terminal beside a built-in system logo, the Grandfetch logo, a custom ASCII logo, or your own image.

Grandfetch is an independent application. It does not call or depend on Neofetch or Fastfetch.

## Highlights

- First-run logo chooser:
  1. Show the operating-system logo.
  2. Show the Grandfetch logo.
  3. Show a custom image selected by file path.
- Render a custom PNG, JPG/JPEG, BMP, GIF, or WebP image directly in the terminal using colored Unicode half-blocks. No Neofetch/Fastfetch installation is needed.
- Show OS, host, user, kernel, uptime, desktop, shell, terminal, architecture, CPU, memory, and disk information.
- Configure logo, image width, colors, and visible information fields.
- Platform-aware configuration path: `%APPDATA%\Grandfetch\config.toml` on Windows and `~/.config/grandfetch/config.toml` on Unix-like systems (or `$XDG_CONFIG_HOME` when set).
- No dependency on external system-information tools on Windows; Windows metrics are queried through PowerShell/CIM. macOS and BSD metrics use their native command-line system interfaces.
- Rust-first codebase. Optional Go, Python, and Ruby helper utilities remain separate from the main executable.

## Supported platforms

| Platform | Status | Notes |
|---|---|---|
| Linux x86_64 / aarch64 | Supported | Reads Linux system information from standard system interfaces. |
| Windows 10/11 | Supported | Use PowerShell or Windows Terminal for best ANSI color/image rendering. |
| macOS | Supported | Uses `sw_vers`, `sysctl`, `vm_stat`, and `df`. |
| FreeBSD | Best effort | Uses `uname`, `sysctl`, and `df`; memory details depend on available sysctl values. |
| OpenBSD / NetBSD / DragonFly BSD | Best effort | General OS, CPU, uptime, and disk information; some memory fields may be unavailable. |

The custom-image mode uses ANSI truecolor and the Unicode upper-half block character. A modern terminal with UTF-8 and truecolor support gives the best result. In terminals without truecolor, use `--no-color` for a monochrome image approximation.

## First run

On the first interactive launch, Grandfetch asks:

```text
Welcome to Grandfetch 0.3.0!
Choose what should appear beside your system information:
  1) Operating-system logo
  2) Grandfetch logo
  3) My own image (PNG, JPG, BMP, GIF or WebP)
Choose 1, 2, or 3:
```
<img src="test.svg" width="280">


For later changes, open the chooser again:

```bash
grandfetch --wizard
```

The selected option is saved in the Grandfetch configuration file.

## Build and run

### Linux

```bash
cargo build --release
./target/release/grandfetch
```

### Windows (PowerShell)

Install the Rust toolchain, open PowerShell in the project folder, then run:

```powershell
cargo build --release
.\target\release\grandfetch.exe
```

### macOS

Install the Rust toolchain, open Terminal in the project folder, then run:

```bash
cargo build --release
./target/release/grandfetch
```

The same Cargo build command is used for FreeBSD and other BSD systems where a supported Rust toolchain is available.

## Custom images

Choose option 3 during first run, or pass an image path:

```bash
grandfetch --image ~/Pictures/my-logo.png
```

Change the image width (8–64 terminal columns):

```bash
grandfetch --image ~/Pictures/my-logo.png --image-width 30
```

The image is displayed only inside Grandfetch's terminal output; it does not change the operating-system wallpaper or desktop background.

Supported formats: PNG, JPG/JPEG, BMP, GIF, WebP.

## Logo and color options

```bash
grandfetch --logo auto
grandfetch --logo grandfetch
grandfetch --logo none
grandfetch --custom-logo ~/my-logo.txt --logo custom
grandfetch --image ~/Pictures/my-logo.png
grandfetch --color green
grandfetch --no-color
grandfetch --wizard
grandfetch --version
grandfetch --help
```

## Configuration

Example configuration:

```toml
logo = "auto" # auto | grandfetch | custom | image | none
custom_logo = ""
custom_image = ""
image_width = 24
color = "cyan" # cyan | green | yellow | blue | magenta | red | white
show_host = true
show_kernel = true
show_uptime = true
show_cpu = true
show_memory = true
show_disk = true
show_desktop = true
show_user = true
show_shell = true
show_terminal = true
show_arch = true
```

Reset to defaults:

```bash
grandfetch --setup
```

Print the configuration path:

```bash
grandfetch --config
```

## Optional language helpers

These utilities are not required by the Rust executable:

```bash
go run ./go/sysprobe
python3 python/config_tool.py --show
python3 python/config_tool.py --reset
python3 python/config_tool.py --path
ruby ruby/theme_tool.rb forest
```

## Cross-platform binaries

The GitHub Actions workflow in `.github/workflows/cross-platform.yml` builds native binaries on Ubuntu, Windows, and macOS. When a `v*` tag is pushed, it also attaches the generated binaries to the GitHub Release.

Expected release assets include:
- `grandfetch-linux-x86_64`
- `grandfetch-windows-x86_64.exe`
- `grandfetch-macos`

To publish the binaries, push the source to GitHub and create/push a version tag such as `v0.3.0`. The workflow builds the binaries on their native operating systems and attaches them to the GitHub Release.

Run the downloaded binary:
- Windows PowerShell: `.\grandfetch-windows-x86_64.exe --wizard`
- macOS: `chmod +x ./grandfetch-macos && ./grandfetch-macos --wizard`
- Linux: `chmod +x ./grandfetch-linux-x86_64 && ./grandfetch-linux-x86_64 --wizard`

## License

MIT. See [LICENSE](LICENSE).

Using Snap

<a href="https://snapcraft.io/grandfetch">
  <img src="https://snapcraft.io/static/images/badges/en/snap-store-black.svg" alt="Get it from the Snap Store" />
</a>


```bash
sudo snap install grandfetch
```
To download our project, you must write in windows 10/windows 11
```bash
scoop bucket add grandfetch https://github.com/adebe9875-collab/scoop-bucket.git
scoop install grandfetch'
```
