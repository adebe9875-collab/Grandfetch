#!/usr/bin/env python3
"""Small helper for viewing and resetting Grandfetch configuration."""
from __future__ import annotations

import argparse
import os
from pathlib import Path
import tempfile

DEFAULT = '''# Grandfetch user configuration
logo = "auto"
custom_logo = ""
color = "cyan"
show_host = true
show_kernel = true
show_uptime = true
show_cpu = true
show_memory = true
show_disk = true
show_desktop = true
'''


def config_path() -> Path:
    xdg = os.environ.get("XDG_CONFIG_HOME")
    base = Path(xdg).expanduser() if xdg and Path(xdg).is_absolute() else Path.home() / ".config"
    return base / "grandfetch" / "config.toml"


def write_default(target: Path) -> None:
    target.parent.mkdir(parents=True, exist_ok=True)
    fd, temporary = tempfile.mkstemp(prefix="config.", suffix=".tmp", dir=target.parent)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as stream:
            stream.write(DEFAULT)
        os.replace(temporary, target)
    except Exception:
        try:
            os.unlink(temporary)
        except FileNotFoundError:
            pass
        raise


def main() -> int:
    parser = argparse.ArgumentParser(description="Grandfetch settings helper")
    action = parser.add_mutually_exclusive_group()
    action.add_argument("--reset", action="store_true", help="write default settings")
    action.add_argument("--show", action="store_true", help="print current settings")
    action.add_argument("--path", action="store_true", help="print the settings path")
    args = parser.parse_args()
    target = config_path()

    try:
        if args.path:
            print(target)
        elif args.reset:
            write_default(target)
            print(f"Default settings written to {target}")
        elif args.show:
            if not target.is_file():
                parser.error(f"configuration does not exist: {target} (run with --reset first)")
            print(f"--- {target} ---")
            print(target.read_text(encoding="utf-8"), end="")
        else:
            parser.print_help()
    except OSError as error:
        parser.exit(1, f"Configuration error: {error}\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
