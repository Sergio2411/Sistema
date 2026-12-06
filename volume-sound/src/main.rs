use std::env;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::Duration;

const DEFAULT_SOUND: &str = "/usr/share/sounds/freedesktop/stereo/audio-volume-change.oga";
const POLL_RELEASE_MS: u64 = 15;

mod x11 {
    use std::ffi::{c_int, c_uint, c_ulong, c_void};
    use std::ptr;

    const BUTTON1_MASK: c_uint = 1 << 8;

    #[link(name = "X11")]
    extern "C" {
        fn XOpenDisplay(display_name: *const i8) -> *mut c_void;
        fn XDefaultRootWindow(display: *mut c_void) -> c_ulong;
        fn XQueryPointer(
            display: *mut c_void,
            w: c_ulong,
            root_return: *mut c_ulong,
            child_return: *mut c_ulong,
            root_x_return: *mut c_int,
            root_y_return: *mut c_int,
            win_x_return: *mut c_int,
            win_y_return: *mut c_int,
            mask_return: *mut c_uint,
        ) -> c_int;
        fn XCloseDisplay(display: *mut c_void) -> c_int;
    }

    pub struct PointerTracker {
        display: *mut c_void,
        root: c_ulong,
    }

    impl PointerTracker {
        pub fn connect() -> Option<Self> {
            // SAFETY: Passing NULL connects to the default DISPLAY from the environment.
            let display = unsafe { XOpenDisplay(ptr::null()) };
            if display.is_null() {
                return None;
            }
            // SAFETY: `display` is valid and non-null.
            let root = unsafe { XDefaultRootWindow(display) };
            Some(Self { display, root })
        }

        pub fn is_left_button_pressed(&self) -> bool {
            let mut root_ret: c_ulong = 0;
            let mut child_ret: c_ulong = 0;
            let mut rx: c_int = 0;
            let mut ry: c_int = 0;
            let mut wx: c_int = 0;
            let mut wy: c_int = 0;
            let mut mask: c_uint = 0;

            // SAFETY: All output pointers are valid stack references and `display` is open.
            let ok = unsafe {
                XQueryPointer(
                    self.display,
                    self.root,
                    &mut root_ret,
                    &mut child_ret,
                    &mut rx,
                    &mut ry,
                    &mut wx,
                    &mut wy,
                    &mut mask,
                )
            };
            ok != 0 && (mask & BUTTON1_MASK) != 0
        }
    }

    impl Drop for PointerTracker {
        fn drop(&mut self) {
            if !self.display.is_null() {
                // SAFETY: `display` was opened by `XOpenDisplay` and has not been closed yet.
                unsafe {
                    XCloseDisplay(self.display);
                }
            }
        }
    }
}

/// Reads the current default sink volume state using `wpctl` with `LC_ALL=C`.
fn get_volume_state() -> Option<String> {
    let output = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .env("LC_ALL", "C")
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// Reaps any finished `pw-play` child processes to avoid zombies.
fn reap_children(children: &mut Vec<Child>) {
    children.retain_mut(|child| matches!(child.try_wait(), Ok(None)));
}

/// Plays the feedback sound at the current system sink volume.
fn play_sound(sound_path: &str, children: &mut Vec<Child>) {
    reap_children(children);

    if let Ok(child) = Command::new("paplay")
        .arg(sound_path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        children.push(child);
    }
}

fn is_left_button_pressed(tracker: &Option<x11::PointerTracker>) -> bool {
    tracker
        .as_ref()
        .is_some_and(x11::PointerTracker::is_left_button_pressed)
}

fn run_loop(sound_path: &str) {
    let mut sub = match Command::new("pactl")
        .arg("subscribe")
        .env("LC_ALL", "C")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(err) => {
            eprintln!("Error al iniciar `pactl subscribe`: {err}");
            return;
        }
    };

    let Some(stdout) = sub.stdout.take() else {
        eprintln!("No se pudo capturar la salida de `pactl subscribe`.");
        let _ = sub.kill();
        return;
    };

    let (tx, rx) = mpsc::channel::<()>();
    let reader_handle = thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if line.contains("Event 'change' on sink #") && tx.send(()).is_err() {
                break;
            }
        }
    });

    let tracker = x11::PointerTracker::connect();
    eprintln!(
        "Rastreo X11 de botón izquierdo: {}",
        if tracker.is_some() { "activo" } else { "inactivo" }
    );
    let mut last_state = get_volume_state();
    let mut pending_play = false;
    let mut children: Vec<Child> = Vec::new();

    loop {
        let event = if pending_play {
            match rx.recv_timeout(Duration::from_millis(POLL_RELEASE_MS)) {
                Ok(()) => Some(true),
                Err(RecvTimeoutError::Timeout) => Some(false),
                Err(RecvTimeoutError::Disconnected) => None,
            }
        } else {
            rx.recv().ok().map(|()| true)
        };

        let Some(has_sink_event) = event else {
            break;
        };

        if has_sink_event {
            if let Some(current_state) = get_volume_state() {
                if last_state.as_ref() != Some(&current_state) {
                    last_state = Some(current_state.clone());
                    if current_state.contains("[MUTED]") {
                        pending_play = false;
                    } else if is_left_button_pressed(&tracker) {
                        pending_play = true;
                    } else {
                        eprintln!("Cambio de volumen ({current_state}) -> reproduciendo sonido");
                        play_sound(sound_path, &mut children);
                        pending_play = false;
                    }
                }
            }
        }

        if pending_play && !is_left_button_pressed(&tracker) {
            eprintln!("Clic soltado -> reproduciendo sonido");
            play_sound(sound_path, &mut children);
            pending_play = false;
        }
    }

    let _ = sub.wait();
    let _ = reader_handle.join();
    reap_children(&mut children);
}

fn main() {
    let sound_path = env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_SOUND.to_string());

    println!("Escuchando cambios de volumen (sonido: {sound_path})...");

    loop {
        run_loop(&sound_path);
        thread::sleep(Duration::from_secs(2));
    }
}
