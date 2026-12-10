# Changelog

## 0.3.0
- Added a first-run chooser for the system logo, Grandfetch logo, or a user-selected image.
- Added terminal image rendering for PNG, JPEG, BMP, GIF, and WebP files using ANSI half-block graphics.
- Added `--wizard`, `--image`, and `--image-width` options.
- Added Windows and macOS system-information backends, plus best-effort BSD support.
- Added user, shell, terminal, and architecture information fields.
- Moved Windows configuration to `%APPDATA%/Grandfetch/config.toml`.
- Added GitHub Actions builds for Linux, Windows, and macOS release binaries.
- Updated the project documentation for cross-platform use.

## 0.2.1
- Fixed configuration parsing for quoted paths and inline comments.
- Added atomic configuration writes and XDG_CONFIG_HOME support.
- Added custom-logo CLI support, version output, and no-color mode.
- Improved CPU detection on ARM systems and disk usage formatting.
- Fixed Go module/build automation and expanded Go tests.
- Improved Python and Ruby configuration helpers.
- Updated CI jobs and project documentation.

## 0.2.0
- Rebuilt around a Rust-first architecture.
- Added distro, Grandfetch, custom, and hidden logo modes.
- Added configurable terminal colors and information fields.
- Added Go system-probe utility.
- Added Python configuration helper.
- Added Ruby theme helper.
- Added GitLab CI checks for all four languages.
- Documented supported features and current limitations.
