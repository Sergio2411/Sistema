use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use udev::MonitorBuilder;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as RandrExt;
use x11rb::rust_connection::RustConnection;

const DEFAULT_PREFERRED_OUTPUT: &str = "DP-1";

fn get_log_file() -> PathBuf {
    let home = env::var("HOME").unwrap_or_else(|_| "/home/sergio".to_string());
    PathBuf::from(home).join(".local/state/wacom-watcher.log")
}

fn log(msg: &str) {
    let now = chrono_lite_time();
    let line = format!("[{}] {}", now, msg);
    println!("{}", line);

    let path = get_log_file();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{}", line);
    }
}

fn chrono_lite_time() -> String {
    let output = Command::new("date")
        .arg("+%Y-%m-%d %H:%M:%S")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "timestamp".to_string());
    output
}

fn get_connected_monitors(conn: &RustConnection, root: u32) -> Vec<(String, i16, i16, u16, u16)> {
    let mut result = Vec::new();
    if let Ok(resources) = conn.randr_get_screen_resources_current(root) {
        if let Ok(reply) = resources.reply() {
            for &output in &reply.outputs {
                if let Ok(info) = conn.randr_get_output_info(output, reply.config_timestamp) {
                    if let Ok(orep) = info.reply() {
                        let name = String::from_utf8_lossy(&orep.name).to_string();
                        if orep.connection == x11rb::protocol::randr::Connection::CONNECTED {
                            if orep.crtc != 0 {
                                if let Ok(crtc_info) = conn.randr_get_crtc_info(orep.crtc, reply.config_timestamp) {
                                    if let Ok(crep) = crtc_info.reply() {
                                        result.push((name, crep.x, crep.y, crep.width, crep.height));
                                        continue;
                                    }
                                }
                            }
                            result.push((name, 0, 0, 0, 0));
                        }
                    }
                }
            }
        }
    }
    result
}

fn get_external_monitor(conn: &RustConnection, root: u32, preferred: &str) -> Option<String> {
    let monitors = get_connected_monitors(conn, root);
    for (name, _, _, _, _) in &monitors {
        if name == preferred {
            return Some(name.clone());
        }
    }
    for (name, _, _, _, _) in &monitors {
        if !name.starts_with("eDP") && !name.starts_with("LVDS") {
            return Some(name.clone());
        }
    }
    None
}

fn get_tablet_devices() -> Vec<(String, String)> {
    let mut devs = Vec::new();
    let output = match Command::new("xinput").arg("list").output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(_) => return devs,
    };

    let keywords = ["wacom", "huion", "xp-pen", "xppen", "ugee", "gaomon", "pen "];

    for line in output.lines() {
        let line_lower = line.to_lowercase();
        if line.contains("slave  pointer") {
            let matches_kw = keywords.iter().any(|k| line_lower.contains(k));
            if matches_kw && !line_lower.contains("touchpad") {
                if let Some(id_pos) = line.find("id=") {
                    let after_id = &line[id_pos + 3..];
                    let id_str: String = after_id.chars().take_while(|c| c.is_ascii_digit()).collect();
                    if !id_str.is_empty() {
                        let name = if let Some(arrow) = line.find("↳") {
                            line[arrow + 3..id_pos].trim().to_string()
                        } else {
                            "Tablet Device".to_string()
                        };
                        devs.push((id_str, name));
                    }
                }
            }
        }
    }

    devs
}

fn is_tablet_correctly_mapped(dev_id: &str, target: &str, conn: &RustConnection, root: u32) -> bool {
    let monitors = get_connected_monitors(conn, root);
    let mut target_geom = None;
    let mut total_w = 0i32;
    let mut total_h = 0i32;

    for (name, x, y, w, h) in &monitors {
        total_w = total_w.max(*x as i32 + *w as i32);
        total_h = total_h.max(*y as i32 + *h as i32);
        if name == target && *w > 0 && *h > 0 {
            target_geom = Some((*x as f32, *y as f32, *w as f32, *h as f32));
        }
    }

    let (tx, ty, tw, th) = match target_geom {
        Some(g) if total_w > 0 && total_h > 0 => g,
        _ => return true,
    };

    let expected_c0 = tw / (total_w as f32);
    let expected_c2 = tx / (total_w as f32);
    let expected_c4 = th / (total_h as f32);
    let expected_c5 = ty / (total_h as f32);

    let output = match Command::new("xinput").args(["list-props", dev_id]).output() {
        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(_) => return true,
    };

    for line in output.lines() {
        if line.contains("Coordinate Transformation Matrix") {
            if let Some(colon) = line.find(':') {
                let parts: Vec<f32> = line[colon + 1..]
                    .split(',')
                    .filter_map(|s| s.trim().parse::<f32>().ok())
                    .collect();
                if parts.len() == 9 {
                    if (parts[0] - expected_c0).abs() > 0.02
                        || (parts[2] - expected_c2).abs() > 0.02
                        || (parts[4] - expected_c4).abs() > 0.02
                        || (parts[5] - expected_c5).abs() > 0.02
                    {
                        return false;
                    }
                    return true;
                }
            }
        }
    }

    false
}

fn remap_tablet(conn: &RustConnection, root: u32, preferred: &str) -> bool {
    let target = match get_external_monitor(conn, root, preferred) {
        Some(t) => t,
        None => return false,
    };

    let devs = get_tablet_devices();
    if devs.is_empty() {
        return false;
    }

    let mut mapped_count = 0;
    for (dev_id, name) in &devs {
        let status = Command::new("xinput")
            .args(["map-to-output", dev_id, &target])
            .status();

        match status {
            Ok(s) if s.success() => {
                mapped_count += 1;
                log(&format!("Tableta mapeada: '{}' (id {}) → {}", name, dev_id, target));
            }
            Ok(s) => {
                log(&format!("Aviso al mapear '{}': exit code {:?}", name, s.code()));
            }
            Err(e) => {
                log(&format!("Error mapeando '{}': {}", name, e));
            }
        }
    }

    mapped_count > 0
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let preferred = env::var("WACOM_TARGET_MONITOR")
        .unwrap_or_else(|_| DEFAULT_PREFERRED_OUTPUT.to_string());

    let (conn, screen_num) = RustConnection::connect(None)?;
    let screen = &conn.setup().roots[screen_num];
    let root = screen.root;

    log("Iniciando servicio wacom-watcher (Rust nativo)...");

    // Initial mapping
    remap_tablet(&conn, root, &preferred);

    // Setup udev monitor
    let mut monitor_socket = match MonitorBuilder::new()
        .and_then(|b| b.match_subsystem("input"))
        .and_then(|b| b.match_subsystem("drm"))
        .and_then(|b| b.listen())
    {
        Ok(s) => Some(s),
        Err(e) => {
            log(&format!("Aviso: no se pudo iniciar monitor udev ({}), usando sondeo periódico.", e));
            None
        }
    };

    let mut last_watchdog = Instant::now();

    loop {
        let mut hardware_event = false;

        // Check udev socket non-blocking
        if let Some(ref mut socket) = monitor_socket {
            let mut iter = socket.iter();
            while let Some(_event) = iter.next() {
                hardware_event = true;
            }
        }

        if hardware_event {
            thread::sleep(Duration::from_millis(400));
            log("Detectado evento de hardware (USB/Pantalla). Re-aplicando mapeo...");
            remap_tablet(&conn, root, &preferred);
            last_watchdog = Instant::now();
        }

        // Gentle watchdog every 15 seconds
        if last_watchdog.elapsed() >= Duration::from_secs(15) {
            last_watchdog = Instant::now();
            if let Some(target) = get_external_monitor(&conn, root, &preferred) {
                let devs = get_tablet_devices();
                let mut needs_fix = false;
                for (dev_id, _) in &devs {
                    if !is_tablet_correctly_mapped(dev_id, &target, &conn, root) {
                        needs_fix = true;
                        break;
                    }
                }
                if needs_fix {
                    log(&format!("Watchdog: se detectó tableta desmapeada. Corrigiendo a {}...", target));
                    remap_tablet(&conn, root, &preferred);
                }
            }
        }

        thread::sleep(Duration::from_millis(250));
    }
}
