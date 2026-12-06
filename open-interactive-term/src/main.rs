use std::env;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

fn shell_quote(s: &str) -> String {
    let escaped = s.replace('\'', "'\"'\"'");
    format!("'{escaped}'")
}

fn main() {
    let mut args = env::args().skip(1);
    let cmd = args
        .next()
        .unwrap_or_else(|| "sudo pacman -S snes9x-gtk".to_string());
    let title = args.next().unwrap_or_else(|| "🎮 Instalador".to_string());

    let inner_script = r#"clear
echo -e "\033[1;36mPresiona ENTER para ejecutar el comando (o edítalo si prefieres):\033[0m\n"
read -e -i "$1" -p "$ " user_cmd
echo ""
if [ -n "$user_cmd" ]; then
    eval "$user_cmd"
fi
echo ""
echo -e "\033[1;32mProceso terminado. Presiona ENTER para cerrar.\033[0m"
read"#;

    let bash_cmd = format!(
        "bash -c {} _ {}",
        shell_quote(inner_script),
        shell_quote(&cmd)
    );

    let mut command = Command::new("xfce4-terminal");
    command
        .arg("--disable-server")
        .arg(format!("--title={title}"))
        .arg("--geometry=85x20")
        .arg("-e")
        .arg(bash_cmd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);

    if let Err(e) = command.spawn() {
        eprintln!("Error al iniciar xfce4-terminal: {e}");
        std::process::exit(1);
    }

    thread::sleep(Duration::from_millis(500));
    let _ = Command::new("wmctrl")
        .args(["-R", &title])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
