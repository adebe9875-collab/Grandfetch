use std::{env, fs, io::{self, Write}, path::{Path, PathBuf}, process::{self, Command}};

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug)]
struct Config {
    logo: String,
    custom_logo: String,
    color: String,
    show_host: bool,
    show_kernel: bool,
    show_uptime: bool,
    show_cpu: bool,
    show_memory: bool,
    show_disk: bool,
    show_desktop: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { logo: "auto".into(), custom_logo: String::new(), color: "cyan".into(),
            show_host: true, show_kernel: true, show_uptime: true, show_cpu: true,
            show_memory: true, show_disk: true, show_desktop: true }
    }
}

fn config_path() -> PathBuf {
    env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_else(|| ".".into())).join(".config"))
        .join("grandfetch/config.toml")
}

fn quote(value: &str) -> String {
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n").replace('\r', "\\r"))
}

fn config_text(c: &Config) -> String {
    format!("logo = {}\ncustom_logo = {}\ncolor = {}\nshow_host = {}\nshow_kernel = {}\nshow_uptime = {}\nshow_cpu = {}\nshow_memory = {}\nshow_disk = {}\nshow_desktop = {}\n",
        quote(&c.logo), quote(&c.custom_logo), quote(&c.color), c.show_host, c.show_kernel,
        c.show_uptime, c.show_cpu, c.show_memory, c.show_disk, c.show_desktop)
}

fn save_config(c: &Config) -> io::Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let tmp = path.with_extension("toml.tmp");
    fs::write(&tmp, config_text(c))?;
    fs::rename(tmp, path)
}

fn parse_string(value: &str) -> String {
    let value = value.trim();
    if let Some(inner) = value.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        let mut out = String::new();
        let mut chars = inner.chars();
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                match chars.next() { Some('n') => out.push('\n'), Some('r') => out.push('\r'), Some('"') => out.push('"'), Some('\\') => out.push('\\'), Some(other) => { out.push('\\'); out.push(other); }, None => out.push('\\') }
            } else { out.push(ch); }
        }
        out
    } else { value.trim_matches('\'').to_string() }
}

fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if escaped { escaped = false; continue; }
        if ch == '\\' && quoted { escaped = true; continue; }
        if ch == '"' { quoted = !quoted; }
        if ch == '#' && !quoted { return &line[..index]; }
    }
    line
}

fn load_config() -> Config {
    let mut config = Config::default();
    let Ok(raw) = fs::read_to_string(config_path()) else { return config; };
    for line in raw.lines() {
        let Some((key, value)) = strip_comment(line).trim().split_once('=') else { continue; };
        let key = key.trim();
        let value = value.trim();
        match key {
            "logo" => config.logo = parse_string(value),
            "custom_logo" => config.custom_logo = parse_string(value),
            "color" => config.color = parse_string(value),
            "show_host" => if let Some(v) = parse_bool(value) { config.show_host = v; },
            "show_kernel" => if let Some(v) = parse_bool(value) { config.show_kernel = v; },
            "show_uptime" => if let Some(v) = parse_bool(value) { config.show_uptime = v; },
            "show_cpu" => if let Some(v) = parse_bool(value) { config.show_cpu = v; },
            "show_memory" => if let Some(v) = parse_bool(value) { config.show_memory = v; },
            "show_disk" => if let Some(v) = parse_bool(value) { config.show_disk = v; },
            "show_desktop" => if let Some(v) = parse_bool(value) { config.show_desktop = v; },
            _ => {}
        }
    }
    config
}

fn parse_bool(value: &str) -> Option<bool> {
    match value.trim() { "true" => Some(true), "false" => Some(false), _ => None }
}

fn read_file(path: &str) -> String { fs::read_to_string(path).unwrap_or_default() }

fn cmd(args: &[&str]) -> String {
    let Some((program, rest)) = args.split_first() else { return String::new(); };
    Command::new(program).args(rest).output().ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_default()
}

fn os_value(key: &str) -> String {
    for line in read_file("/etc/os-release").lines() {
        if let Some((name, value)) = line.split_once('=') {
            if name == key { return parse_string(value); }
        }
    }
    String::new()
}

fn pretty_bytes(bytes: u64) -> String {
    const GIB: u64 = 1024 * 1024 * 1024;
    if bytes >= GIB { format!("{:.1} GiB", bytes as f64 / GIB as f64) }
    else { format!("{:.0} MiB", bytes as f64 / (1024 * 1024) as f64) }
}

fn memory() -> String {
    let mut total = 0_u64;
    let mut available = 0_u64;
    for line in read_file("/proc/meminfo").lines() {
        let mut parts = line.split_whitespace();
        let key = parts.next().unwrap_or("");
        let value = parts.next().and_then(|v| v.parse::<u64>().ok()).unwrap_or(0).saturating_mul(1024);
        match key { "MemTotal:" => total = value, "MemAvailable:" => available = value, _ => {} }
    }
    if total == 0 { "Unavailable".into() }
    else { format!("{} / {}", pretty_bytes(total.saturating_sub(available)), pretty_bytes(total)) }
}

fn uptime() -> String {
    let seconds = read_file("/proc/uptime").split_whitespace().next()
        .and_then(|v| v.split('.').next()).and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
    format!("{}d {}h {}m", seconds / 86400, (seconds % 86400) / 3600, (seconds % 3600) / 60)
}

fn cpu() -> String {
    let info = read_file("/proc/cpuinfo");
    info.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        if matches!(key.trim(), "model name" | "Hardware" | "Processor") && !value.trim().is_empty() { Some(value.trim().to_string()) } else { None }
    }).unwrap_or_else(|| cmd(&["uname", "-m"]).if_empty("Unavailable"))
}

fn disk() -> String {
    cmd(&["df", "-hP", "/"]).lines().nth(1)
        .and_then(|line| {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() >= 5 { Some(format!("{} used / {} available ({})", fields[2], fields[3], fields[4])) } else { None }
        }).unwrap_or_else(|| "Unavailable".into())
}

trait EmptyFallback { fn if_empty(self, fallback: &str) -> String; }
impl EmptyFallback for String {
    fn if_empty(self, fallback: &str) -> String { if self.trim().is_empty() { fallback.into() } else { self } }
}

fn color_code(color: &str) -> &'static str {
    match color { "green" => "32", "yellow" => "33", "blue" => "34", "magenta" => "35", "red" => "31", "white" => "37", _ => "36" }
}

fn logo(config: &Config) -> String {
    if config.logo == "none" { return String::new(); }
    if config.logo == "custom" {
        return fs::read_to_string(&config.custom_logo).unwrap_or_else(|_| "[Custom logo file not found]".into());
    }
    if config.logo == "grandfetch" {
        return r#"   ____                 _ _____      _       _
  / ___|_ __ __ _ _ __ | |  ___|__ | |_ ___| |__
 | |  _| '__/ _` | '_ \| | |_ / _ \| __/ __| '_ \
 | |_| | | | (_| | | | | |  _| (_) | || (__| | | |
  \____|_|  \__,_|_| |_|_|_|  \___/ \__\___|_| |_|"#.into();
    }
    match os_value("ID").to_lowercase().as_str() {
        "ubuntu" => r#"            .-/+oossssoo+/-. 
        `:+ssssssssssssssssss+:`
      -+ssssssssssssssssssyyssss+-
    .ossssssssssssssssssdMMMNysssso.
   /sssssssshNMMMyhhyyyyhmNMMMNhssssss/"#.into(),
        "debian" => r#"       _,met$$$$$gg.
    ,g$$$$$$$$$$$$$$$P.
  ,g$$P"        ""Y$$."#.into(),
        "fedora" => r#"       .',;:cc;,'.
     ,ooolcloooo:
    .looooooool
    .;looooool."#.into(),
        _ => format!("       [{}]\n", os_value("PRETTY_NAME").if_empty("Linux")),
    }
}

fn print_info(config: &Config, no_color: bool) {
    let mut rows = vec![("OS", os_value("PRETTY_NAME").if_empty("Linux"))];
    if config.show_host { rows.push(("Host", cmd(&["hostname"]).if_empty("Unknown"))); }
    if config.show_kernel { rows.push(("Kernel", cmd(&["uname", "-r"]).if_empty("Unknown"))); }
    if config.show_uptime { rows.push(("Uptime", uptime())); }
    if config.show_desktop {
        let desktop = env::var("XDG_CURRENT_DESKTOP").or_else(|_| env::var("DESKTOP_SESSION")).unwrap_or_else(|_| "Unknown".into());
        rows.push(("Desktop", desktop));
    }
    if config.show_cpu { rows.push(("CPU", cpu())); }
    if config.show_memory { rows.push(("Memory", memory())); }
    if config.show_disk { rows.push(("Disk /", disk())); }

    let art: Vec<String> = logo(config).lines().map(str::to_owned).collect();
    let width = rows.iter().map(|row| row.0.len()).max().unwrap_or(0);
    let count = art.len().max(rows.len());
    println!();
    for index in 0..count {
        let left = art.get(index).map(String::as_str).unwrap_or("");
        let colored = if no_color { left.to_string() } else { format!("\x1b[{}m{}\x1b[0m", color_code(&config.color), left) };
        if let Some((key, value)) = rows.get(index) {
            let label = if no_color { format!("{:width$}", key, width = width) } else { format!("\x1b[1m{:width$}\x1b[0m", key, width = width) };
            println!("{}   {} : {}", colored, label, value);
        } else { println!("{}", colored); }
    }
    println!("\nGrandfetch {VERSION} • MIT • {}", config_path().display());
}

fn valid_logo(value: &str) -> bool { matches!(value, "auto" | "grandfetch" | "custom" | "none") }
fn valid_color(value: &str) -> bool { matches!(value, "cyan" | "green" | "yellow" | "blue" | "magenta" | "red" | "white") }

fn help() {
    println!("Grandfetch {VERSION}\nUsage: grandfetch [OPTIONS]\n  --setup              Reset settings to defaults\n  --config             Print the configuration file path\n  --logo MODE          auto | grandfetch | custom | none\n  --custom-logo PATH   Set the custom ASCII logo file\n  --color NAME         cyan | green | yellow | blue | magenta | red | white\n  --no-color           Disable logo color\n  --version            Print version\n  --help, -h           Show this help");
}

fn run() -> Result<(), i32> {
    let mut config = load_config();
    let args: Vec<String> = env::args().skip(1).collect();
    let mut no_color = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--help" | "-h" => { help(); return Ok(()); }
            "--version" | "-V" => { println!("Grandfetch {VERSION}"); return Ok(()); }
            "--setup" => { config = Config::default(); save_config(&config).map_err(|e| { eprintln!("Config error: {e}"); 1 })?; println!("Default settings saved."); return Ok(()); }
            "--config" => { println!("{}", config_path().display()); return Ok(()); }
            "--no-color" => no_color = true,
            "--logo" | "--color" | "--custom-logo" => {
                let option = args[index].as_str();
                index += 1;
                let Some(value) = args.get(index) else { eprintln!("Missing value for {option}."); return Err(2); };
                match option { "--logo" => config.logo = value.clone(), "--color" => config.color = value.clone(), _ => config.custom_logo = value.clone() }
            }
            option => { eprintln!("Unknown option: {option}. Use --help."); return Err(2); }
        }
        index += 1;
    }
    if !valid_logo(&config.logo) { eprintln!("Invalid logo mode: {}", config.logo); return Err(2); }
    if !valid_color(&config.color) { eprintln!("Invalid color: {}", config.color); return Err(2); }
    if config.logo == "custom" && (config.custom_logo.is_empty() || !Path::new(&config.custom_logo).is_file()) {
        eprintln!("Custom logo file not found. Set it with --custom-logo PATH or in the config file."); return Err(2);
    }
    if let Err(error) = save_config(&config) { eprintln!("Warning: cannot save config: {error}"); }
    print_info(&config, no_color);
    let _ = io::stdout().flush();
    Ok(())
}

fn main() { if let Err(code) = run() { process::exit(code); } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn quoted_values_round_trip() {
        let original = "a path/with #hash and \\\"quotes\\\"";
        assert_eq!(parse_string(&quote(original)), original);
    }
    #[test] fn comments_inside_quotes_are_preserved() {
        assert_eq!(strip_comment("custom_logo = \"/tmp/logo#1.txt\" # note"), "custom_logo = \"/tmp/logo#1.txt\" ");
    }
    #[test] fn boolean_parser_rejects_invalid_values() {
        assert_eq!(parse_bool("true"), Some(true));
        assert_eq!(parse_bool("false"), Some(false));
        assert_eq!(parse_bool("yes"), None);
    }
    #[test] fn option_validation_is_strict() {
        assert!(valid_logo("auto")); assert!(!valid_logo("random"));
        assert!(valid_color("cyan")); assert!(!valid_color("orange"));
    }
}
