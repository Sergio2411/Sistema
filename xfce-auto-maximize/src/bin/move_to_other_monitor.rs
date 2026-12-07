use std::fs;
use std::thread;
use std::time::Duration;

use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as RandrExt;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageData, ClientMessageEvent, ConfigureWindowAux, ConnectionExt,
    EventMask, PropMode, Window, CLIENT_MESSAGE_EVENT,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as WrapperConnectionExt;

const LOCK_FILE: &str = "/dev/shm/.xfce_moving_window";

struct Atoms {
    net_active_window: Atom,
    net_wm_state: Atom,
    net_wm_state_maximized_vert: Atom,
    net_wm_state_maximized_horz: Atom,
    net_wm_state_fullscreen: Atom,
    motif_wm_hints: Atom,
}

impl Atoms {
    fn new(conn: &RustConnection) -> Result<Self, Box<dyn std::error::Error>> {
        let net_active_window = conn.intern_atom(false, b"_NET_ACTIVE_WINDOW")?.reply()?.atom;
        let net_wm_state = conn.intern_atom(false, b"_NET_WM_STATE")?.reply()?.atom;
        let net_wm_state_maximized_vert = conn.intern_atom(false, b"_NET_WM_STATE_MAXIMIZED_VERT")?.reply()?.atom;
        let net_wm_state_maximized_horz = conn.intern_atom(false, b"_NET_WM_STATE_MAXIMIZED_HORZ")?.reply()?.atom;
        let net_wm_state_fullscreen = conn.intern_atom(false, b"_NET_WM_STATE_FULLSCREEN")?.reply()?.atom;
        let motif_wm_hints = conn.intern_atom(false, b"_MOTIF_WM_HINTS")?.reply()?.atom;

        Ok(Self {
            net_active_window,
            net_wm_state,
            net_wm_state_maximized_vert,
            net_wm_state_maximized_horz,
            net_wm_state_fullscreen,
            motif_wm_hints,
        })
    }
}

#[derive(Clone, Copy, Debug)]
struct Monitor {
    x: i16,
    width: u16,
}

fn find_top_level_frame(conn: &RustConnection, root: Window, win: Window) -> Window {
    let mut curr = win;
    while let Ok(cookie) = conn.query_tree(curr) {
        if let Ok(reply) = cookie.reply() {
            if reply.parent == root || reply.parent == 0 {
                return curr;
            }
            curr = reply.parent;
        } else {
            break;
        }
    }
    win
}

fn ensure_window_can_move(conn: &RustConnection, atoms: &Atoms, win: Window) {
    if let Ok(prop) = conn.get_property(
        false,
        win,
        atoms.motif_wm_hints,
        atoms.motif_wm_hints,
        0,
        5,
    ) {
        if let Ok(reply) = prop.reply() {
            if reply.format == 32 && reply.value.len() >= 8 {
                let mut vals: Vec<u32> = reply
                    .value32()
                    .map(|iter| iter.collect())
                    .unwrap_or_default();
                if vals.len() >= 2 && vals[1] != 1 {
                    vals[1] = 1; // MWM_FUNC_ALL
                    let _ = conn.change_property32(
                        PropMode::REPLACE,
                        win,
                        atoms.motif_wm_hints,
                        atoms.motif_wm_hints,
                        &vals,
                    );
                    let _ = conn.flush();
                }
            }
        }
    }
}

fn send_net_wm_state(
    conn: &RustConnection,
    atoms: &Atoms,
    root: Window,
    win: Window,
    action: u32, // 0: remove, 1: add
    prop1: Atom,
    prop2: Atom,
) {
    let event = ClientMessageEvent {
        response_type: CLIENT_MESSAGE_EVENT,
        format: 32,
        sequence: 0,
        window: win,
        type_: atoms.net_wm_state,
        data: ClientMessageData::from([action, prop1, prop2, 1, 0]),
    };

    let mask = EventMask::SUBSTRUCTURE_NOTIFY | EventMask::SUBSTRUCTURE_REDIRECT;
    let _ = conn.send_event(false, root, mask, event);
    let _ = conn.flush();
}

fn activate_window(conn: &RustConnection, atoms: &Atoms, root: Window, win: Window) {
    let event = ClientMessageEvent {
        response_type: CLIENT_MESSAGE_EVENT,
        format: 32,
        sequence: 0,
        window: win,
        type_: atoms.net_active_window,
        data: ClientMessageData::from([1, 0, 0, 0, 0]),
    };

    let mask = EventMask::SUBSTRUCTURE_NOTIFY | EventMask::SUBSTRUCTURE_REDIRECT;
    let _ = conn.send_event(false, root, mask, event);
    let _ = conn.flush();
}

fn is_window_maximized(conn: &RustConnection, atoms: &Atoms, win: Window) -> bool {
    if let Ok(prop) = conn.get_property(
        false,
        win,
        atoms.net_wm_state,
        AtomEnum::ATOM,
        0,
        32,
    ) {
        if let Ok(reply) = prop.reply() {
            if reply.format == 32 {
                if let Some(states) = reply.value32() {
                    let mut has_h = false;
                    let mut has_v = false;
                    for atom in states {
                        if atom == atoms.net_wm_state_maximized_horz {
                            has_h = true;
                        } else if atom == atoms.net_wm_state_maximized_vert {
                            has_v = true;
                        }
                    }
                    return has_h && has_v;
                }
            }
        }
    }
    false
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (conn, screen_num) = RustConnection::connect(None)?;
    let screen = &conn.setup().roots[screen_num];
    let root = screen.root;

    let atoms = Atoms::new(&conn)?;

    // 1. Get active window
    let active_prop = conn.get_property(
        false,
        root,
        atoms.net_active_window,
        AtomEnum::WINDOW,
        0,
        1,
    )?.reply()?;

    let win = match active_prop.value32().and_then(|mut it| it.next()) {
        Some(w) if w != 0 && w != root => w,
        _ => return Ok(()),
    };

    ensure_window_can_move(&conn, &atoms, win);

    // Find the reparented top-level frame window managed by xfwm4
    let top_frame = find_top_level_frame(&conn, root, win);

    // 2. Get monitors from XRandR
    let mut monitors = Vec::new();
    if let Ok(reply) = conn.randr_get_monitors(root, true)?.reply() {
        for m in reply.monitors {
            monitors.push(Monitor {
                x: m.x,
                width: m.width,
            });
        }
    }

    if monitors.len() < 2 {
        monitors = vec![
            Monitor { x: 0, width: 1360 },
            Monitor { x: 1360, width: 1366 },
        ];
    }
    monitors.sort_by_key(|m| m.x);

    // 3. Determine current monitor from top frame coordinates
    let frame_geom = conn.get_geometry(top_frame)?.reply()?;
    let win_center_x = frame_geom.x + (frame_geom.width / 2) as i16;

    let dst_mon = if win_center_x >= monitors[0].x
        && win_center_x < (monitors[0].x + monitors[0].width as i16)
    {
        monitors[1]
    } else {
        monitors[0]
    };

    // 4. Lock to avoid interference with background daemon
    let _ = fs::write(LOCK_FILE, b"1");

    // 5. Unmaximize to allow xfwm4 to move window across monitor boundary
    send_net_wm_state(
        &conn,
        &atoms,
        root,
        win,
        0, // remove
        atoms.net_wm_state_maximized_horz,
        atoms.net_wm_state_maximized_vert,
    );
    let _ = conn.flush();

    // Give xfwm4 70ms to complete unmaximize animation/geometry
    thread::sleep(Duration::from_millis(70));

    // 6. Move window into destination monitor
    let new_x = dst_mon.x + 50;
    let new_y = 50;

    let _ = conn.configure_window(
        top_frame,
        &ConfigureWindowAux::new().x(new_x as i32).y(new_y),
    );
    let _ = conn.configure_window(
        win,
        &ConfigureWindowAux::new().x(new_x as i32).y(new_y),
    );
    let _ = conn.flush();

    // Give xfwm4 70ms to register position in destination monitor
    thread::sleep(Duration::from_millis(70));

    // 7. Remove lock file BEFORE maximizing so any system hook works
    let _ = fs::remove_file(LOCK_FILE);

    // 8. Maximize window on the new monitor
    send_net_wm_state(
        &conn,
        &atoms,
        root,
        win,
        1, // add
        atoms.net_wm_state_maximized_horz,
        atoms.net_wm_state_maximized_vert,
    );
    activate_window(&conn, &atoms, root, win);
    let _ = conn.flush();

    // 9. Retry verification: verify that it is actually maximized
    for _ in 0..5 {
        thread::sleep(Duration::from_millis(40));
        if is_window_maximized(&conn, &atoms, win) {
            break;
        }
        send_net_wm_state(
            &conn,
            &atoms,
            root,
            win,
            1, // add
            atoms.net_wm_state_maximized_horz,
            atoms.net_wm_state_maximized_vert,
        );
        let _ = conn.flush();
    }

    Ok(())
}
