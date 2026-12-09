# Grandfetch

**Grandfetch 0.2.1** is an open-source, customizable Linux system-information tool for the terminal. It displays a distribution logo, the Grandfetch logo, a custom text logo, or no logo beside a concise system summary.

- **Primary language:** Rust
- **Companion utilities:** Go, Python, Ruby
- **License:** MIT
- **Target:** Linux

The Rust executable is the main application. Go, Python, and Ruby are optional companion utilities and are not required to run Grandfetch.

## Features
- Select `auto`, `grandfetch`, `custom`, or `none` logo mode.
- Change terminal color and visible information fields.
- Show OS, hostname, kernel, uptime, desktop session, CPU, memory, and root filesystem usage.
- Save settings in `~/.config/grandfetch/config.toml`.
- No third-party Rust dependencies.
- GitLab CI jobs for Rust, Go, Python, and Ruby.

## Requirements
Linux and stable Rust to build. Go 1.20+, Python 3, and Ruby 3 are only needed for the optional helpers.

## Build and run
```bash
git clone https://gitlab.com/YOUR-NAMESPACE/grandfetch.git
cd grandfetch
cargo build --release
./target/release/grandfetch
```

## Logo and color
```bash
grandfetch --logo auto
grandfetch --logo grandfetch
grandfetch --logo none
grandfetch --color green
grandfetch --custom-logo ~/my-logo.txt --logo custom
grandfetch --no-color
grandfetch --version
grandfetch --help
```
For a custom ASCII logo, use `grandfetch --custom-logo /path/to/logo.txt --logo custom`, or set `custom_logo` and `logo = "custom"` in the config file.

## Configuration
First run creates `~/.config/grandfetch/config.toml`. Example:
```toml
logo = "auto" # auto | grandfetch | custom | none
custom_logo = ""
color = "cyan" # cyan | green | yellow | blue | magenta | red | white
show_host = true
show_kernel = true
show_uptime = true
show_cpu = true
show_memory = true
show_disk = true
show_desktop = true
```
Reset to defaults with `grandfetch --setup`.

## Optional language helpers
```bash
go run ./go/sysprobe
python3 python/config_tool.py --show
python3 python/config_tool.py --reset
python3 python/config_tool.py --path
ruby ruby/theme_tool.rb forest
```

## GitLab publishing
Create a blank GitLab project named `grandfetch`, extract this archive, then run:
```bash
git init
git add .
git commit -m "Grandfetch 0.2.1 initial release"
git branch -M main
git remote add origin https://gitlab.com/YOUR-NAMESPACE/grandfetch.git
git push -u origin main
```
Replace `YOUR-NAMESPACE` with your GitLab username or group.

## Project summary for GitLab
Grandfetch is a Rust-first, open-source Linux system information fetch utility. It provides configurable distro/brand ASCII logos, terminal colors, and a concise overview of the operating system, host, kernel, uptime, desktop session, CPU, memory, and root filesystem. Optional Go, Python, and Ruby utilities support system probing and configuration/theme management. Licensed under MIT.

## Current limitations
This release targets Linux. GPU details, battery health, package counts, and cross-platform support are not implemented yet. Logo art is intentionally simple and customizable.

## License
MIT. See [LICENSE](LICENSE).
