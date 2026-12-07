use std::collections::HashSet;
use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};

const MARKET: &str = "es-ES";
const MAX_SAVED_IMAGES: usize = 30;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct BingResponse {
    images: Vec<BingImage>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct BingImage {
    startdate: Option<String>,
    title: Option<String>,
    copyright: Option<String>,
    urlbase: Option<String>,
    url: Option<String>,
}

fn get_home() -> PathBuf {
    PathBuf::from(env::var("HOME").unwrap_or_else(|_| "/home/sergio".to_string()))
}

fn get_wallpaper_dir() -> PathBuf {
    get_home().join("Imágenes").join("Bing")
}

fn get_log_dir() -> PathBuf {
    get_home().join(".local").join("share").join("bing-wallpaper")
}

fn log(msg: &str) {
    let now = Command::new("date")
        .arg("+%Y-%m-%d %H:%M:%S")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "timestamp".to_string());

    let formatted = format!("[{}] {}", now, msg);
    println!("{}", formatted);

    let log_dir = get_log_dir();
    let _ = fs::create_dir_all(&log_dir);
    let log_file = log_dir.join("bing-wallpaper.log");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(log_file) {
        let _ = writeln!(f, "{}", formatted);
    }
}

fn sanitize_filename(name: &str) -> String {
    let mut cleaned = String::new();
    for c in name.chars() {
        if matches!(c, '\\' | '/' | '*' | '?' | ':' | '"' | '<' | '>' | '|') {
            continue;
        }
        if c == ' ' {
            cleaned.push('_');
        } else {
            cleaned.push(c);
        }
    }
    cleaned.chars().take(80).collect()
}

fn wait_for_network(max_attempts: usize, delay_secs: u64) -> bool {
    let test_url = "https://www.bing.com";
    for i in 1..=max_attempts {
        match ureq::get(test_url)
            .set("User-Agent", "Mozilla/5.0")
            .timeout(Duration::from_secs(5))
            .call()
        {
            Ok(_) => return true,
            Err(e) => {
                log(&format!("Esperando conexión a internet... (intento {}/{}): {}", i, max_attempts, e));
                thread::sleep(Duration::from_secs(delay_secs));
            }
        }
    }
    false
}

fn fetch_bing_metadata() -> Result<BingImage, Box<dyn std::error::Error>> {
    let api_url = format!("https://www.bing.com/HPImageArchive.aspx?format=js&idx=0&n=1&mkt={}", MARKET);
    let resp: BingResponse = ureq::get(&api_url)
        .set("User-Agent", "Mozilla/5.0")
        .timeout(Duration::from_secs(10))
        .call()?
        .into_json()?;

    resp.images
        .into_iter()
        .next()
        .ok_or_else(|| "No se encontraron imágenes en la respuesta de Bing.".into())
}

fn cleanup_old_images(dir: &Path) {
    if let Ok(entries) = fs::read_dir(dir) {
        let mut jpgs = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if name.ends_with(".jpg") && name != "latest.jpg" {
                        if let Ok(meta) = path.metadata() {
                            if let Ok(mtime) = meta.modified() {
                                jpgs.push((mtime, path));
                            }
                        }
                    }
                }
            }
        }

        // Sort descending by modified time
        jpgs.sort_by(|a, b| b.0.cmp(&a.0));

        if jpgs.len() > MAX_SAVED_IMAGES {
            for (_, old_path) in jpgs.iter().skip(MAX_SAVED_IMAGES) {
                if let Ok(_) = fs::remove_file(old_path) {
                    log(&format!("Limpieza: eliminado fondo antiguo {:?}", old_path.file_name()));
                }
            }
        }
    }
}

fn download_image(img_info: &BingImage) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let wall_dir = get_wallpaper_dir();
    fs::create_dir_all(&wall_dir)?;

    let date_str = img_info.startdate.clone().unwrap_or_else(|| "today".to_string());
    let title_str = img_info.title.clone().unwrap_or_else(|| "BingWallpaper".to_string());
    let clean_title = sanitize_filename(&title_str);
    let target_filename = format!("{}_{}.jpg", date_str, clean_title);
    let target_path = wall_dir.join(&target_filename);

    // Save info json
    let meta_path = wall_dir.join("current_info.json");
    if let Ok(json_bytes) = serde_json::to_vec_pretty(img_info) {
        let _ = fs::write(meta_path, json_bytes);
    }

    // Reuse if already exists and size > 50KB
    if target_path.exists() {
        if let Ok(meta) = target_path.metadata() {
            if meta.len() > 50_000 {
                log(&format!("La imagen de hoy ya estaba descargada: {:?}", target_path));
                return Ok(target_path);
            }
        }
    }

    // Candidate URLs: UHD first, then 1080p, then fallback url
    let mut candidate_urls = Vec::new();
    if let Some(ref base) = img_info.urlbase {
        candidate_urls.push(format!("https://www.bing.com{}_UHD.jpg", base));
        candidate_urls.push(format!("https://www.bing.com{}_1920x1080.jpg", base));
    }
    if let Some(ref rel_url) = img_info.url {
        candidate_urls.push(format!("https://www.bing.com{}", rel_url));
    }

    let mut downloaded = false;
    for url in candidate_urls {
        log(&format!("Intentando descargar: {}", url));
        let resp = ureq::get(&url)
            .set("User-Agent", "Mozilla/5.0")
            .timeout(Duration::from_secs(20))
            .call();

        if let Ok(res) = resp {
            let mut bytes = Vec::new();
            if res.into_reader().read_to_end(&mut bytes).is_ok() && bytes.len() > 50_000 {
                fs::write(&target_path, &bytes)?;
                log(&format!("Descargada correctamente ({} bytes) en {:?}", bytes.len(), target_path));
                downloaded = true;
                break;
            }
        }
    }

    if !downloaded {
        return Err("No se pudo descargar la imagen desde ninguna URL candidata.".into());
    }

    // Update latest.jpg symlink
    let latest_symlink = wall_dir.join("latest.jpg");
    let _ = fs::remove_file(&latest_symlink);
    #[cfg(unix)]
    let _ = std::os::unix::fs::symlink(target_path.file_name().unwrap(), &latest_symlink);

    cleanup_old_images(&wall_dir);

    Ok(target_path)
}

fn set_xfce_wallpaper(image_path: &Path) {
    let str_path = match image_path.to_str() {
        Some(s) => s,
        None => return,
    };

    let mut monitors = HashSet::new();
    // Parse xrandr outputs
    if let Ok(output) = Command::new("xrandr").arg("--query").output() {
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            if line.contains(" connected") {
                if let Some(m_name) = line.split_whitespace().next() {
                    monitors.insert(format!("monitor{}", m_name));
                    monitors.insert(m_name.to_string());
                }
            }
        }
    }

    // Inspect existing xfconf properties
    if let Ok(output) = Command::new("xfconf-query").args(["-c", "xfce4-desktop", "-l"]).output() {
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            if line.starts_with("/backdrop/screen") {
                let parts: Vec<&str> = line.split('/').collect();
                if parts.len() > 3 {
                    monitors.insert(parts[3].to_string());
                }
            }
        }
    }

    monitors.insert("monitor0".to_string());
    monitors.insert("monitoreDP-1".to_string());
    monitors.insert("monitorDP-1".to_string());
    monitors.insert("eDP-1".to_string());
    monitors.insert("DP-1".to_string());

    for mon in &monitors {
        for ws in 0..4 {
            let prop_img = format!("/backdrop/screen0/{}/workspace{}/last-image", mon, ws);
            let prop_style = format!("/backdrop/screen0/{}/workspace{}/image-style", mon, ws);

            let _ = Command::new("xfconf-query")
                .args(["-c", "xfce4-desktop", "-p", &prop_img, "-n", "-t", "string", "-s", str_path])
                .status();

            let _ = Command::new("xfconf-query")
                .args(["-c", "xfce4-desktop", "-p", &prop_style, "-n", "-t", "int", "-s", "5"])
                .status();
        }
    }

    let _ = Command::new("xfconf-query")
        .args(["-c", "xfce4-desktop", "-p", "/backdrop/single-workspace-mode", "-n", "-t", "bool", "-s", "true"])
        .status();

    let _ = Command::new("xfdesktop").arg("--reload").status();
    log(&format!("Fondo de pantalla actualizado en XFCE: {}", str_path));
}

fn set_cosmic_wallpaper(image_path: &Path) {
    let str_path = match image_path.to_str() {
        Some(s) => s,
        None => return,
    };

    let cosmic_dir = get_home().join(".config").join("cosmic");
    if !cosmic_dir.exists() {
        return;
    }

    let escaped_path = str_path.replace('\\', "\\\\").replace('"', "\\\"");
    let ron_entry = format!(
        "(\n    output: \"all\",\n    source: Path(\"{}\"),\n    filter_by_theme: false,\n    rotation_frequency: 0,\n    transition_duration: 0,\n    filter_method: Linear,\n    scaling_mode: Zoom,\n    sampling_method: Alphanumeric,\n)\n",
        escaped_path
    );

    let targets = [
        "com.system76.CosmicBackground",
        "com.system76.CosmicBackground.Dark",
        "com.system76.CosmicBackground.Light",
    ];

    for dir_name in &targets {
        let v1_dir = cosmic_dir.join(dir_name).join("v1");
        if fs::create_dir_all(&v1_dir).is_ok() {
            let all_tmp = v1_dir.join("all.tmp");
            let all_dst = v1_dir.join("all");
            if fs::write(&all_tmp, &ron_entry).is_ok() {
                let _ = fs::rename(&all_tmp, &all_dst);
            }

            let same_tmp = v1_dir.join("same-on-all.tmp");
            let same_dst = v1_dir.join("same-on-all");
            if fs::write(&same_tmp, "true\n").is_ok() {
                let _ = fs::rename(&same_tmp, &same_dst);
            }
        }
    }

    log(&format!("Fondo de pantalla actualizado en COSMIC Wayland: {}", str_path));
}

fn set_gnome_fallback(image_path: &Path) {
    let uri = format!("file://{}", image_path.display());
    let _ = Command::new("gsettings")
        .args(["set", "org.gnome.desktop.background", "picture-uri", &uri])
        .status();
    let _ = Command::new("gsettings")
        .args(["set", "org.gnome.desktop.background", "picture-uri-dark", &uri])
        .status();
    let _ = Command::new("gsettings")
        .args(["set", "org.gnome.desktop.background", "picture-options", "zoom"])
        .status();
}

fn send_notification(img_info: &BingImage, image_path: &Path) {
    let title = img_info.title.as_deref().unwrap_or("Fondo del día de Bing");
    let copyright = img_info.copyright.as_deref().unwrap_or("");
    let body = format!("{}\nFondo actualizado automáticamente.", copyright);

    let _ = Command::new("notify-send")
        .args([
            "-a", "Bing Wallpaper",
            "-i", image_path.to_str().unwrap_or(""),
            title,
            &body,
        ])
        .status();
}

fn main() {
    log("Iniciando actualización de fondo de Bing (Rust nativo)...");
    if !wait_for_network(12, 5) {
        log("No se pudo establecer conexión a internet. Se aborta la actualización.");
        std::process::exit(1);
    }

    match fetch_bing_metadata() {
        Ok(img_info) => match download_image(&img_info) {
            Ok(target_path) => {
                let desktop = env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_uppercase();
                if desktop.contains("COSMIC") || get_home().join(".config").join("cosmic").exists() {
                    set_cosmic_wallpaper(&target_path);
                }
                if desktop.contains("XFCE") {
                    set_xfce_wallpaper(&target_path);
                }
                set_gnome_fallback(&target_path);
                send_notification(&img_info, &target_path);
                log("¡Fondo de Bing actualizado con éxito!");
            }
            Err(e) => {
                log(&format!("Error descargando imagen de Bing: {}", e));
                std::process::exit(1);
            }
        },
        Err(e) => {
            log(&format!("Error obteniendo metadata de Bing: {}", e));
            std::process::exit(1);
        }
    }
}
