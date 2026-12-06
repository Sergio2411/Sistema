use std::env;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

#[derive(Debug)]
struct WindowInfo {
    hex_id: String,
    num_id: u64,
    wm_class: String,
}

fn parse_wmctrl_line(line: &str) -> Option<WindowInfo> {
    let mut parts = line.split_whitespace();
    let hex_id = parts.next()?.to_string();
    let _desktop = parts.next()?;
    let wm_class = parts.next()?.to_string();
    let clean_hex = hex_id.trim_start_matches("0x");
    let num_id = u64::from_str_radix(clean_hex, 16).ok()?;
    Some(WindowInfo {
        hex_id,
        num_id,
        wm_class,
    })
}

fn list_matching_windows(pattern: &str) -> Vec<WindowInfo> {
    let Ok(output) = Command::new("wmctrl").arg("-lx").output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }

    let pat_lower = pattern.to_lowercase();
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .filter_map(parse_wmctrl_line)
        .filter(|w| w.wm_class.to_lowercase().contains(&pat_lower))
        .collect()
}

fn get_active_window_id() -> Option<u64> {
    let output = Command::new("xdotool").arg("getactivewindow").output().ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<u64>()
        .ok()
}

fn minimize_window(num_id: u64) {
    let _ = Command::new("xdotool")
        .args(["windowminimize", &num_id.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn focus_window(hex_id: &str) {
    let _ = Command::new("wmctrl")
        .args(["-i", "-a", hex_id])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn launch_command(cmd: &str, args: &[String]) {
    let mut command = Command::new(cmd);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);

    if let Err(e) = command.spawn() {
        eprintln!("Error al lanzar '{cmd}': {e}");
        std::process::exit(1);
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("Uso: focus-or-launch <wm_class_pattern> <comando> [args...]");
        std::process::exit(2);
    }

    let pattern = &args[0];
    let cmd = &args[1];
    let cmd_args = &args[2..];

    let matches = list_matching_windows(pattern);
    if matches.is_empty() {
        launch_command(cmd, cmd_args);
        return;
    }

    let active_id = get_active_window_id();
    if let Some(active) = active_id.and_then(|id| matches.iter().find(|w| w.num_id == id)) {
        minimize_window(active.num_id);
    } else {
        focus_window(&matches[0].hex_id);
    }
}
