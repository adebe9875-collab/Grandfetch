use std::{
    env,
    fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::{self, Command},
    time::{SystemTime, UNIX_EPOCH},
};

use image::{imageops::FilterType, GenericImageView};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug)]
struct Config {
    logo: String,
    custom_logo: String,
    custom_image: String,
    image_width: u32,
    color: String,
    show_host: bool,
    show_kernel: bool,
    show_uptime: bool,
    show_cpu: bool,
    show_memory: bool,
    show_disk: bool,
    show_desktop: bool,
    show_user: bool,
    show_shell: bool,
    show_terminal: bool,
    show_arch: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            logo: "auto".into(),
            custom_logo: String::new(),
            custom_image: String::new(),
            image_width: 24,
            color: "cyan".into(),
            show_host: true,
            show_kernel: true,
            show_uptime: true,
            show_cpu: true,
            show_memory: true,
            show_disk: true,
            show_desktop: true,
            show_user: true,
            show_shell: true,
            show_terminal: true,
            show_arch: true,
        }
    }
}

#[cfg(windows)]
fn config_path() -> PathBuf {
    let base = env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Grandfetch").join("config.toml")
}

#[cfg(not(windows))]
fn config_path() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| {
            PathBuf::from(env::var_os("HOME").unwrap_or_else(|| ".".into())).join(".config")
        })
        .join("grandfetch/config.toml")
}

fn quote(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
    )
}

fn config_text(config: &Config) -> String {
    format!(
        "logo = {}\ncustom_logo = {}\ncustom_image = {}\nimage_width = {}\ncolor = {}\nshow_host = {}\nshow_kernel = {}\nshow_uptime = {}\nshow_cpu = {}\nshow_memory = {}\nshow_disk = {}\nshow_desktop = {}\nshow_user = {}\nshow_shell = {}\nshow_terminal = {}\nshow_arch = {}\n",
        quote(&config.logo),
        quote(&config.custom_logo),
        quote(&config.custom_image),
        config.image_width,
        quote(&config.color),
        config.show_host,
        config.show_kernel,
        config.show_uptime,
        config.show_cpu,
        config.show_memory,
        config.show_disk,
        config.show_desktop,
        config.show_user,
        config.show_shell,
        config.show_terminal,
        config.show_arch
    )
}

fn save_config(config: &Config) -> io::Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, config_text(config))?;

    // Windows does not consistently replace an existing destination on rename.
    #[cfg(windows)]
    if path.exists() {
        fs::remove_file(&path)?;
    }

    fs::rename(tmp, path)
}

fn parse_string(value: &str) -> String {
    let value = value.trim();
    if let Some(inner) = value.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        let mut out = String::new();
        let mut chars = inner.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => out.push('\\'),
                }
            } else {
                out.push(ch);
            }
        }
        out
    } else {
        value.trim_matches('\'').to_string()
    }
}

fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && quoted {
            escaped = true;
            continue;
        }
        if ch == '"' {
            quoted = !quoted;
        }
        if ch == '#' && !quoted {
            return &line[..index];
        }
    }
    line
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.trim() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn load_config() -> Config {
    let mut config = Config::default();
    let Ok(raw) = fs::read_to_string(config_path()) else {
        return config;
    };

    for line in raw.lines() {
        let Some((key, value)) = strip_comment(line).trim().split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "logo" => config.logo = parse_string(value),
            "custom_logo" => config.custom_logo = parse_string(value),
            "custom_image" => config.custom_image = parse_string(value),
            "image_width" => {
                if let Ok(width) = value.parse::<u32>() {
                    config.image_width = width.clamp(8, 64);
                }
            }
            "color" => config.color = parse_string(value),
            "show_host" => {
                if let Some(v) = parse_bool(value) {
                    config.show_host = v;
                }
            }
            "show_kernel" => {
                if let Some(v) = parse_bool(value) {
                    config.show_kernel = v;
                }
            }
            "show_uptime" => {
                if let Some(v) = parse_bool(value) {
                    config.show_uptime = v;
                }
            }
            "show_cpu" => {
                if let Some(v) = parse_bool(value) {
                    config.show_cpu = v;
                }
            }
            "show_memory" => {
                if let Some(v) = parse_bool(value) {
                    config.show_memory = v;
                }
            }
            "show_disk" => {
                if let Some(v) = parse_bool(value) {
                    config.show_disk = v;
                }
            }
            "show_desktop" => {
                if let Some(v) = parse_bool(value) {
                    config.show_desktop = v;
                }
            }
            "show_user" => {
                if let Some(v) = parse_bool(value) {
                    config.show_user = v;
                }
            }
            "show_shell" => {
                if let Some(v) = parse_bool(value) {
                    config.show_shell = v;
                }
            }
            "show_terminal" => {
                if let Some(v) = parse_bool(value) {
                    config.show_terminal = v;
                }
            }
            "show_arch" => {
                if let Some(v) = parse_bool(value) {
                    config.show_arch = v;
                }
            }
            _ => {}
        }
    }
    config
}

fn read_file(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

fn cmd(args: &[&str]) -> String {
    let Some((program, rest)) = args.split_first() else {
        return String::new();
    };
    Command::new(program)
        .args(rest)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_default()
}

fn powershell(script: &str) -> String {
    #[cfg(windows)]
    {
        Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                script,
            ])
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| {
                String::from_utf8_lossy(&output.stdout)
                    .trim()
                    .trim_start_matches('\u{feff}')
                    .to_string()
            })
            .unwrap_or_default()
    }
    #[cfg(not(windows))]
    {
        let _ = script;
        String::new()
    }
}

fn linux_os_value(key: &str) -> String {
    for line in read_file("/etc/os-release").lines() {
        if let Some((name, value)) = line.split_once('=') {
            if name == key {
                return parse_string(value);
            }
        }
    }
    String::new()
}

trait EmptyFallback {
    fn if_empty(self, fallback: &str) -> String;
}

impl EmptyFallback for String {
    fn if_empty(self, fallback: &str) -> String {
        if self.trim().is_empty() {
            fallback.into()
        } else {
            self
        }
    }
}

fn system_name() -> String {
    match env::consts::OS {
        "windows" => powershell(
            "(Get-CimInstance Win32_OperatingSystem).Caption",
        )
        .if_empty("Microsoft Windows"),
        "macos" => {
            let name = cmd(&["sw_vers", "-productName"]).if_empty("macOS");
            let version = cmd(&["sw_vers", "-productVersion"]);
            if version.is_empty() {
                name
            } else {
                format!("{name} {version}")
            }
        }
        "linux" => linux_os_value("PRETTY_NAME").if_empty("Linux"),
        "freebsd" | "openbsd" | "netbsd" | "dragonfly" => {
            let name = cmd(&["uname", "-s"]).if_empty(env::consts::OS);
            let version = cmd(&["uname", "-r"]);
            if version.is_empty() {
                name
            } else {
                format!("{name} {version}")
            }
        }
        other => other.to_string(),
    }
}

fn host_name() -> String {
    if cfg!(windows) {
        env::var("COMPUTERNAME").unwrap_or_else(|_| "Unknown".into())
    } else {
        env::var("HOSTNAME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| cmd(&["hostname"]).if_empty("Unknown"))
    }
}

fn kernel_version() -> String {
    if cfg!(windows) {
        powershell("[Environment]::OSVersion.Version.ToString()").if_empty("Windows")
    } else {
        cmd(&["uname", "-r"]).if_empty("Unknown")
    }
}

fn format_uptime(seconds: u64) -> String {
    format!(
        "{}d {}h {}m",
        seconds / 86_400,
        (seconds % 86_400) / 3_600,
        (seconds % 3_600) / 60
    )
}

fn uptime() -> String {
    if cfg!(windows) {
        let seconds = powershell(
            "[int64]((Get-Date) - (Get-CimInstance Win32_OperatingSystem).LastBootUpTime).TotalSeconds",
        );
        return seconds
            .parse::<u64>()
            .map(format_uptime)
            .unwrap_or_else(|_| "Unavailable".into());
    }

    if env::consts::OS == "linux" {
        let seconds = read_file("/proc/uptime")
            .split_whitespace()
            .next()
            .and_then(|v| v.split('.').next())
            .and_then(|v| v.parse::<u64>().ok());
        return seconds
            .map(format_uptime)
            .unwrap_or_else(|| "Unavailable".into());
    }

    // macOS and the BSDs expose the boot timestamp through sysctl.
    let boot = cmd(&["sysctl", "-n", "kern.boottime"]);
    let boot_epoch = boot
        .split("sec =")
        .nth(1)
        .and_then(|tail| tail.split(|c: char| !c.is_ascii_digit()).next())
        .and_then(|value| value.parse::<u64>().ok());

    if let Some(started) = boot_epoch {
        if let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) {
            return format_uptime(now.as_secs().saturating_sub(started));
        }
    }

    cmd(&["uptime", "-p"]).if_empty("Unavailable")
}

fn pretty_bytes(bytes: u64) -> String {
    const GIB: u64 = 1024 * 1024 * 1024;
    if bytes >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB as f64)
    } else {
        format!("{:.0} MiB", bytes as f64 / (1024 * 1024) as f64)
    }
}

fn linux_memory() -> String {
    let mut total = 0_u64;
    let mut available = 0_u64;
    for line in read_file("/proc/meminfo").lines() {
        let mut parts = line.split_whitespace();
        let key = parts.next().unwrap_or("");
        let value = parts
            .next()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0)
            .saturating_mul(1024);
        match key {
            "MemTotal:" => total = value,
            "MemAvailable:" => available = value,
            _ => {}
        }
    }
    if total == 0 {
        "Unavailable".into()
    } else {
        format!(
            "{} / {}",
            pretty_bytes(total.saturating_sub(available)),
            pretty_bytes(total)
        )
    }
}

fn windows_memory() -> String {
    let output = powershell(
        "$os = Get-CimInstance Win32_OperatingSystem; [Console]::Write(\"$([int64]$os.TotalVisibleMemorySize * 1024);$([int64]$os.FreePhysicalMemory * 1024)\")",
    );
    let mut values = output.split(';').filter_map(|part| part.parse::<u64>().ok());
    match (values.next(), values.next()) {
        (Some(total), Some(free)) if total > 0 => format!(
            "{} / {}",
            pretty_bytes(total.saturating_sub(free)),
            pretty_bytes(total)
        ),
        _ => "Unavailable".into(),
    }
}

fn sysctl_first(names: &[&str]) -> Option<u64> {
    names.iter().find_map(|name| {
        cmd(&["sysctl", "-n", name])
            .parse::<u64>()
            .ok()
    })
}

fn unix_sysctl_memory() -> String {
    let Some(total) = sysctl_first(&["hw.memsize", "hw.physmem64", "hw.physmem"]) else {
        return "Unavailable".into();
    };

    let free_bytes = if env::consts::OS == "freebsd" {
        let pages = sysctl_first(&["vm.stats.vm.v_free_count"]).unwrap_or(0);
        let page_size = sysctl_first(&["hw.pagesize"]).unwrap_or(4096);
        pages.saturating_mul(page_size)
    } else if env::consts::OS == "macos" {
        let page_size = cmd(&["sysctl", "-n", "hw.pagesize"])
            .parse::<u64>()
            .unwrap_or(4096);
        let stats = cmd(&["vm_stat"]);
        let free_pages: u64 = stats
            .lines()
            .filter(|line| {
                line.starts_with("Pages free:")
                    || line.starts_with("Pages inactive:")
                    || line.starts_with("Pages speculative:")
            })
            .filter_map(|line| line.split(':').nth(1))
            .filter_map(|value| value.trim().trim_end_matches('.').parse::<u64>().ok())
            .sum();
        free_pages.saturating_mul(page_size)
    } else {
        0
    };

    if free_bytes == 0 {
        format!("{} total", pretty_bytes(total))
    } else {
        format!(
            "{} / {}",
            pretty_bytes(total.saturating_sub(free_bytes)),
            pretty_bytes(total)
        )
    }
}

fn memory() -> String {
    match env::consts::OS {
        "windows" => windows_memory(),
        "linux" => linux_memory(),
        "macos" | "freebsd" | "openbsd" | "netbsd" | "dragonfly" => {
            unix_sysctl_memory()
        }
        _ => "Unavailable".into(),
    }
}

fn cpu() -> String {
    match env::consts::OS {
        "windows" => powershell(
            "(Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name)",
        )
        .if_empty(
            &env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "Unavailable".into()),
        ),
        "macos" => cmd(&["sysctl", "-n", "machdep.cpu.brand_string"])
            .if_empty(&cmd(&["sysctl", "-n", "hw.model"]).if_empty("Unavailable")),
        "linux" => {
            let info = read_file("/proc/cpuinfo");
            info.lines()
                .find_map(|line| {
                    let (key, value) = line.split_once(':')?;
                    if matches!(
                        key.trim(),
                        "model name" | "Hardware" | "Processor"
                    ) && !value.trim().is_empty()
                    {
                        Some(value.trim().to_string())
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| cmd(&["uname", "-m"]).if_empty("Unavailable"))
        }
        _ => cmd(&["sysctl", "-n", "hw.model"])
            .if_empty(&cmd(&["uname", "-m"]).if_empty("Unavailable")),
    }
}

fn disk() -> String {
    if cfg!(windows) {
        let output = powershell(
            "$d = Get-CimInstance Win32_LogicalDisk -Filter \"DeviceID='C:'\"; [Console]::Write(\"$($d.Size);$($d.FreeSpace)\")",
        );
        let mut values = output.split(';').filter_map(|part| part.parse::<u64>().ok());
        return match (values.next(), values.next()) {
            (Some(total), Some(free)) if total > 0 => format!(
                "{} used / {} available",
                pretty_bytes(total.saturating_sub(free)),
                pretty_bytes(free)
            ),
            _ => "Unavailable".into(),
        };
    }

    cmd(&["df", "-hP", "/"])
        .lines()
        .nth(1)
        .and_then(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() >= 5 {
                Some(format!(
                    "{} used / {} available ({})",
                    fields[2], fields[3], fields[4]
                ))
            } else {
                None
            }
        })
        .unwrap_or_else(|| "Unavailable".into())
}

fn desktop() -> String {
    match env::consts::OS {
        "windows" => "Windows Desktop".into(),
        "macos" => "Aqua".into(),
        _ => env::var("XDG_CURRENT_DESKTOP")
            .or_else(|_| env::var("DESKTOP_SESSION"))
            .unwrap_or_else(|_| "Unknown".into()),
    }
}

fn terminal_name() -> String {
    env::var("TERM_PROGRAM")
        .or_else(|_| env::var("WT_SESSION").map(|_| "Windows Terminal".into()))
        .or_else(|_| env::var("TERM"))
        .unwrap_or_else(|_| "Unknown".into())
}

fn color_code(color: &str) -> &'static str {
    match color {
        "green" => "32",
        "yellow" => "33",
        "blue" => "34",
        "magenta" => "35",
        "red" => "31",
        "white" => "37",
        _ => "36",
    }
}

fn system_logo() -> String {
    match env::consts::OS {
        "windows" => r#"        .----------------.
       |   WINDOWS      |
       |   /\   /\      |
       |  /  \ /  \     |
       |  \  / \  /     |
       |   \/   \/      |
        '----------------'"#
            .into(),
        "macos" => r#"             .:'  
          _ :'_
        .'`_`-'_``.
       :__________.-'
       :_________:
        :________`-;
         `.__.-.__.'"#
            .into(),
        "freebsd" => r#"  _____
 |     |
 |_____|  FreeBSD
  | | |"#
            .into(),
        "openbsd" => r#"   _____
  /     \
 |  BSD  |
  \_____/"#
            .into(),
        "netbsd" => r#"  ______
 |  NetBSD
 |______/"#
            .into(),
        "dragonfly" => r#"   DragonFly
  <\____/>"#
            .into(),
        _ => {
            match linux_os_value("ID").to_lowercase().as_str() {
                "ubuntu" => r#"            .-/+oossssoo+/-. 
        `:+ssssssssssssssssss+:`
      -+ssssssssssssssssssyyssss+-
    .ossssssssssssssssssdMMMNysssso.
   /sssssssshNMMMyhhyyyyhmNMMMNhssssss/"#
                    .into(),
                "debian" => r#"       _,met$$$$$gg.
    ,g$$$$$$$$$$$$$$$P.
  ,g$$P"        ""Y$$."#
                    .into(),
                "fedora" => r#"       .',;:cc;,'.
     ,ooolcloooo:
    .looooooool
    .;looooool."#
                    .into(),
                _ => format!("       [{}]\n", system_name()),
            }
        }
    }
}

fn expand_user_path(value: &str) -> PathBuf {
    if value == "~" {
        return env::var_os("HOME")
            .or_else(|| env::var_os("USERPROFILE"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(value));
    }
    if let Some(rest) = value.strip_prefix("~/").or_else(|| value.strip_prefix("~\\")) {
        if let Some(home) = env::var_os("HOME").or_else(|| env::var_os("USERPROFILE")) {
            return PathBuf::from(home).join(rest);
        }
    }
    PathBuf::from(value)
}

fn composite_rgba(pixel: image::Rgba<u8>) -> [u8; 3] {
    let alpha = pixel[3] as u16;
    [
        ((pixel[0] as u16 * alpha) / 255) as u8,
        ((pixel[1] as u16 * alpha) / 255) as u8,
        ((pixel[2] as u16 * alpha) / 255) as u8,
    ]
}

fn render_custom_image(
    path: &str,
    requested_width: u32,
    use_color: bool,
) -> Result<Vec<String>, String> {
    let path = expand_user_path(path);
    let image = image::open(&path)
        .map_err(|error| format!("Cannot open custom image '{}': {error}", path.display()))?;

    let (original_width, original_height) = image.dimensions();
    if original_width == 0 || original_height == 0 {
        return Err("The selected image has invalid dimensions.".into());
    }

    // Each terminal cell displays two vertical pixels using the upper-half block.
    let width = requested_width.clamp(8, 64);
    let mut height = ((original_height as f64 * width as f64 / original_width as f64).round()
        as u32)
        .clamp(2, 128);
    if height % 2 != 0 {
        height = (height + 1).min(128);
    }

    let resized = image::imageops::resize(
        &image.to_rgba8(),
        width,
        height,
        FilterType::Lanczos3,
    );

    let mut lines = Vec::with_capacity((height / 2) as usize);
    for y in (0..height).step_by(2) {
        let mut line = String::new();
        for x in 0..width {
            let top = composite_rgba(*resized.get_pixel(x, y));
            let bottom = composite_rgba(*resized.get_pixel(x, (y + 1).min(height - 1)));

            if use_color {
                line.push_str(&format!(
                    "\x1b[38;2;{};{};{}m\x1b[48;2;{};{};{}m▀",
                    top[0], top[1], top[2], bottom[0], bottom[1], bottom[2]
                ));
            } else {
                let top_brightness =
                    (top[0] as u16 * 30 + top[1] as u16 * 59 + top[2] as u16 * 11) / 100;
                let bottom_brightness = (bottom[0] as u16 * 30
                    + bottom[1] as u16 * 59
                    + bottom[2] as u16 * 11)
                    / 100;
                let average = (top_brightness + bottom_brightness) / 2;
                line.push(match average {
                    0..=25 => ' ',
                    26..=70 => '░',
                    71..=130 => '▒',
                    131..=190 => '▓',
                    _ => '█',
                });
            }
        }
        if use_color {
            line.push_str("\x1b[0m");
        }
        lines.push(line);
    }
    Ok(lines)
}

fn logo(config: &Config, no_color: bool) -> Result<Vec<String>, String> {
    match config.logo.as_str() {
        "none" => Ok(Vec::new()),
        "custom" => fs::read_to_string(&config.custom_logo)
            .map(|content| content.lines().map(str::to_owned).collect())
            .map_err(|error| format!("Cannot read custom ASCII logo: {error}")),
        "image" => render_custom_image(
            &config.custom_image,
            config.image_width,
            !no_color,
        ),
        "grandfetch" => Ok(r#"   ____                 _ _____      _       _
  / ___|_ __ __ _ _ __ | |  ___|__ | |_ ___| |__
 | |  _| '__/ _` | '_ \| | |_ / _ \| __/ __| '_ \
 | |_| | | | (_| | | | | |  _| (_) | || (__| | | |
  \____|_|  \__,_|_| |_|_|_|  \___| \__\___|_| |_|"#
            .lines()
            .map(str::to_owned)
            .collect()),
        _ => Ok(system_logo().lines().map(str::to_owned).collect()),
    }
}

fn print_info(config: &Config, no_color: bool) -> Result<(), String> {
    let mut rows: Vec<(&str, String)> = vec![("OS", system_name())];
    if config.show_host {
        rows.push(("Host", host_name()));
    }
    if config.show_user {
        rows.push((
            "User",
            env::var("USERNAME")
                .or_else(|_| env::var("USER"))
                .unwrap_or_else(|_| "Unknown".into()),
        ));
    }
    if config.show_kernel {
        rows.push(("Kernel", kernel_version()));
    }
    if config.show_uptime {
        rows.push(("Uptime", uptime()));
    }
    if config.show_desktop {
        rows.push(("Desktop", desktop()));
    }
    if config.show_shell {
        rows.push((
            "Shell",
            env::var("SHELL")
                .or_else(|_| env::var("COMSPEC"))
                .unwrap_or_else(|_| "Unknown".into()),
        ));
    }
    if config.show_terminal {
        rows.push(("Terminal", terminal_name()));
    }
    if config.show_arch {
        rows.push(("Arch", env::consts::ARCH.into()));
    }
    if config.show_cpu {
        rows.push(("CPU", cpu()));
    }
    if config.show_memory {
        rows.push(("Memory", memory()));
    }
    if config.show_disk {
        rows.push(("Disk", disk()));
    }

    let art = logo(config, no_color)?;
    let label_width = rows.iter().map(|row| row.0.len()).max().unwrap_or(0);
    let count = art.len().max(rows.len());

    println!();
    for index in 0..count {
        let left = art.get(index).map(String::as_str).unwrap_or("");
        let colored_logo = if no_color || config.logo == "image" {
            left.to_string()
        } else {
            format!("\x1b[{}m{}\x1b[0m", color_code(&config.color), left)
        };

        if let Some((key, value)) = rows.get(index) {
            let label = if no_color {
                format!("{:label_width$}", key, label_width = label_width)
            } else {
                format!(
                    "\x1b[1m{:label_width$}\x1b[0m",
                    key,
                    label_width = label_width
                )
            };
            println!("{}   {} : {}", colored_logo, label, value);
        } else {
            println!("{}", colored_logo);
        }
    }

    println!(
        "\nGrandfetch {VERSION} • MIT • {}",
        config_path().display()
    );
    Ok(())
}

fn valid_logo(value: &str) -> bool {
    matches!(value, "auto" | "grandfetch" | "custom" | "image" | "none")
}

fn valid_color(value: &str) -> bool {
    matches!(
        value,
        "cyan" | "green" | "yellow" | "blue" | "magenta" | "red" | "white"
    )
}

fn first_run_wizard(config: &mut Config) -> io::Result<()> {
    println!("\nWelcome to Grandfetch {VERSION}!");
    println!("Choose what should appear beside your system information:");
    println!("  1) Operating-system logo");
    println!("  2) Grandfetch logo");
    println!("  3) My own image (PNG, JPG, BMP, GIF or WebP)");
    loop {
        print!("Choose 1, 2, or 3: ");
        io::stdout().flush()?;
        let mut choice = String::new();
        if io::stdin().read_line(&mut choice)? == 0 {
            return Ok(());
        }
        match choice.trim() {
            "1" => {
                config.logo = "auto".into();
                break;
            }
            "2" => {
                config.logo = "grandfetch".into();
                break;
            }
            "3" => {
                loop {
                    print!("Image file path: ");
                    io::stdout().flush()?;
                    let mut path = String::new();
                    if io::stdin().read_line(&mut path)? == 0 {
                        return Ok(());
                    }
                    let path = path.trim();
                    let expanded = expand_user_path(path);
                    if image::open(&expanded).is_ok() {
                        config.logo = "image".into();
                        let stored_path = fs::canonicalize(&expanded).unwrap_or(expanded);
                        config.custom_image = stored_path.to_string_lossy().into_owned();
                        break;
                    }
                    println!("Could not read that image. Check the path and try again.");
                }
                break;
            }
            _ => println!("Please enter 1, 2, or 3."),
        }
    }
    Ok(())
}

fn help() {
    println!(
        "Grandfetch {VERSION}\n\
Usage: grandfetch [OPTIONS]\n\
  --wizard               Open the first-run logo chooser\n\
  --setup                Reset settings to defaults\n\
  --config               Print the configuration file path\n\
  --logo MODE            auto | grandfetch | custom | image | none\n\
  --custom-logo PATH     Set a custom ASCII logo file\n\
  --image PATH           Display a custom image beside system information\n\
  --image-width N        Image width in terminal columns (8-64)\n\
  --color NAME           cyan | green | yellow | blue | magenta | red | white\n\
  --no-color             Disable logo colors\n\
  --version              Print version\n\
  --help, -h             Show this help"
    );
}

fn run() -> Result<(), i32> {
    let args: Vec<String> = env::args().skip(1).collect();
    let interactive = io::stdin().is_terminal() && io::stdout().is_terminal();
    let force_wizard = args.iter().any(|arg| arg == "--wizard");
    let first_launch = args.is_empty() && !config_path().exists();

    if interactive && (force_wizard || first_launch) {
        let mut chosen = load_config();
        first_run_wizard(&mut chosen).map_err(|error| {
            eprintln!("Setup error: {error}");
            1
        })?;
        save_config(&chosen).map_err(|error| {
            eprintln!("Cannot save configuration: {error}");
            1
        })?;
        println!("Logo choice saved.");
    } else if force_wizard && !interactive {
        eprintln!("The logo chooser needs an interactive terminal.");
        return Err(2);
    }

    let mut config = load_config();
    let mut no_color = env::var_os("NO_COLOR").is_some() || !io::stdout().is_terminal();
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--help" | "-h" => {
                help();
                return Ok(());
            }
            "--version" | "-V" => {
                println!("Grandfetch {VERSION}");
                return Ok(());
            }
            "--wizard" => {}
            "--setup" => {
                config = Config::default();
                save_config(&config).map_err(|error| {
                    eprintln!("Config error: {error}");
                    1
                })?;
                println!("Default settings saved.");
                return Ok(());
            }
            "--config" => {
                println!("{}", config_path().display());
                return Ok(());
            }
            "--no-color" => no_color = true,
            "--logo" | "--color" | "--custom-logo" | "--image" | "--image-width" => {
                let option = args[index].as_str();
                index += 1;
                let Some(value) = args.get(index) else {
                    eprintln!("Missing value for {option}.");
                    return Err(2);
                };
                match option {
                    "--logo" => config.logo = value.clone(),
                    "--color" => config.color = value.clone(),
                    "--custom-logo" => config.custom_logo = value.clone(),
                    "--image" => {
                        config.logo = "image".into();
                        let expanded = expand_user_path(value);
                        let stored_path = fs::canonicalize(&expanded).unwrap_or(expanded);
                        config.custom_image = stored_path.to_string_lossy().into_owned();
                    }
                    "--image-width" => match value.parse::<u32>() {
                        Ok(width) if (8..=64).contains(&width) => {
                            config.image_width = width;
                        }
                        _ => {
                            eprintln!("Image width must be a number from 8 to 64.");
                            return Err(2);
                        }
                    },
                    _ => {}
                }
            }
            option => {
                eprintln!("Unknown option: {option}. Use --help.");
                return Err(2);
            }
        }
        index += 1;
    }

    if !valid_logo(&config.logo) {
        eprintln!("Invalid logo mode: {}", config.logo);
        return Err(2);
    }
    if !valid_color(&config.color) {
        eprintln!("Invalid color: {}", config.color);
        return Err(2);
    }
    if config.logo == "custom"
        && (config.custom_logo.is_empty() || !Path::new(&config.custom_logo).is_file())
    {
        eprintln!(
            "Custom ASCII logo not found. Set it with --custom-logo PATH or in the config file."
        );
        return Err(2);
    }
    if config.logo == "image" {
        if config.custom_image.is_empty() {
            eprintln!("Choose an image with --image PATH or use grandfetch --wizard.");
            return Err(2);
        }
        if let Err(error) = image::open(expand_user_path(&config.custom_image)) {
            eprintln!("Cannot open custom image '{}': {error}", config.custom_image);
            return Err(2);
        }
    }

    if let Err(error) = save_config(&config) {
        eprintln!("Warning: cannot save config: {error}");
    }
    print_info(&config, no_color).map_err(|error| {
        eprintln!("{error}");
        1
    })?;
    let _ = io::stdout().flush();
    Ok(())
}

fn main() {
    if let Err(code) = run() {
        process::exit(code);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_values_round_trip() {
        let original = "a path/with #hash and \\\"quotes\\\"";
        assert_eq!(parse_string(&quote(original)), original);
    }

    #[test]
    fn comments_inside_quotes_are_preserved() {
        assert_eq!(
            strip_comment("custom_image = \"/tmp/logo#1.png\" # note"),
            "custom_image = \"/tmp/logo#1.png\" "
        );
    }

    #[test]
    fn boolean_parser_rejects_invalid_values() {
        assert_eq!(parse_bool("true"), Some(true));
        assert_eq!(parse_bool("false"), Some(false));
        assert_eq!(parse_bool("yes"), None);
    }

    #[test]
    fn option_validation_is_strict() {
        assert!(valid_logo("auto"));
        assert!(valid_logo("image"));
        assert!(!valid_logo("random"));
        assert!(valid_color("cyan"));
        assert!(!valid_color("orange"));
    }

    #[test]
    fn config_round_trip_contains_platform_and_image_options() {
        let config = Config::default();
        let text = config_text(&config);
        assert!(text.contains("custom_image = \"\""));
        assert!(text.contains("image_width = 24"));
        assert!(text.contains("show_terminal = true"));
    }
}
