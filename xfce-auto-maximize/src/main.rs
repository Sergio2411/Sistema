use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::thread;
use std::time::Duration;

use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as RandrExt;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageData, ClientMessageEvent, ConfigureWindowAux, ConnectionExt,
    EventMask, KeyButMask, PropMode, Window, CLIENT_MESSAGE_EVENT,
};
use x11rb::rust_connection::RustConnection;
use x11rb::wrapper::ConnectionExt as WrapperConnectionExt;

const LOCK_FILE: &str = "/dev/shm/.xfce_moving_window";
const DRAG_THRESHOLD: i16 = 4;

#[derive(Clone, Copy)]
pub struct Atoms {
    pub net_client_list: Atom,
    pub net_active_window: Atom,
    pub net_wm_state: Atom,
    pub net_wm_state_maximized_vert: Atom,
    pub net_wm_state_maximized_horz: Atom,
    pub net_wm_state_hidden: Atom,
    pub net_wm_state_fullscreen: Atom,
    pub net_wm_window_type: Atom,
    pub net_wm_window_type_normal: Atom,
    pub net_wm_window_type_dialog: Atom,
    pub net_wm_window_type_dock: Atom,
    pub net_wm_window_type_desktop: Atom,
    pub net_wm_window_type_toolbar: Atom,
    pub net_wm_window_type_menu: Atom,
    pub net_wm_window_type_utility: Atom,
    pub net_wm_window_type_splash: Atom,
    pub net_wm_window_type_notification: Atom,
    pub net_wm_allowed_actions: Atom,
    pub net_wm_action_maximize_horz: Atom,
    pub net_wm_action_maximize_vert: Atom,
    pub motif_wm_hints: Atom,
    pub wm_transient_for: Atom,
}

impl Atoms {
    pub fn new(conn: &RustConnection) -> Result<Self, Box<dyn std::error::Error>> {
        let net_client_list = conn.intern_atom(false, b"_NET_CLIENT_LIST")?.reply()?.atom;
        let net_active_window = conn.intern_atom(false, b"_NET_ACTIVE_WINDOW")?.reply()?.atom;
        let net_wm_state = conn.intern_atom(false, b"_NET_WM_STATE")?.reply()?.atom;
        let net_wm_state_maximized_vert = conn.intern_atom(false, b"_NET_WM_STATE_MAXIMIZED_VERT")?.reply()?.atom;
        let net_wm_state_maximized_horz = conn.intern_atom(false, b"_NET_WM_STATE_MAXIMIZED_HORZ")?.reply()?.atom;
        let net_wm_state_hidden = conn.intern_atom(false, b"_NET_WM_STATE_HIDDEN")?.reply()?.atom;
        let net_wm_state_fullscreen = conn.intern_atom(false, b"_NET_WM_STATE_FULLSCREEN")?.reply()?.atom;
        let net_wm_window_type = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE")?.reply()?.atom;
        let net_wm_window_type_normal = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_NORMAL")?.reply()?.atom;
        let net_wm_window_type_dialog = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_DIALOG")?.reply()?.atom;
        let net_wm_window_type_dock = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_DOCK")?.reply()?.atom;
        let net_wm_window_type_desktop = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_DESKTOP")?.reply()?.atom;
        let net_wm_window_type_toolbar = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_TOOLBAR")?.reply()?.atom;
        let net_wm_window_type_menu = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_MENU")?.reply()?.atom;
        let net_wm_window_type_utility = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_UTILITY")?.reply()?.atom;
        let net_wm_window_type_splash = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_SPLASH")?.reply()?.atom;
        let net_wm_window_type_notification = conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_NOTIFICATION")?.reply()?.atom;
        let net_wm_allowed_actions = conn.intern_atom(false, b"_NET_WM_ALLOWED_ACTIONS")?.reply()?.atom;
        let net_wm_action_maximize_horz = conn.intern_atom(false, b"_NET_WM_ACTION_MAXIMIZE_HORZ")?.reply()?.atom;
        let net_wm_action_maximize_vert = conn.intern_atom(false, b"_NET_WM_ACTION_MAXIMIZE_VERT")?.reply()?.atom;
        let motif_wm_hints = conn.intern_atom(false, b"_MOTIF_WM_HINTS")?.reply()?.atom;
        let wm_transient_for = AtomEnum::WM_TRANSIENT_FOR.into();

        Ok(Self {
            net_client_list,
            net_active_window,
            net_wm_state,
            net_wm_state_maximized_vert,
            net_wm_state_maximized_horz,
            net_wm_state_hidden,
            net_wm_state_fullscreen,
            net_wm_window_type,
            net_wm_window_type_normal,
            net_wm_window_type_dialog,
            net_wm_window_type_dock,
            net_wm_window_type_desktop,
            net_wm_window_type_toolbar,
            net_wm_window_type_menu,
            net_wm_window_type_utility,
            net_wm_window_type_splash,
            net_wm_window_type_notification,
            net_wm_allowed_actions,
            net_wm_action_maximize_horz,
            net_wm_action_maximize_vert,
            motif_wm_hints,
            wm_transient_for,
        })
    }
}

#[derive(Debug, Clone)]
pub struct MonitorLayout {
    pub split_x: i16,
    pub total_width: i16,
}

impl MonitorLayout {
    pub fn detect(conn: &RustConnection, root: Window) -> Self {
        // Fallback default: 1360 boundary (DP-1 at 0, eDP-1 at 1360)
        let default_layout = MonitorLayout {
            split_x: 1360,
            total_width: 2726,
        };

        let monitors_reply = match conn.randr_get_monitors(root, true) {
            Ok(cookie) => cookie.reply().ok(),
            Err(_) => None,
        };

        if let Some(reply) = monitors_reply {
            let mut mons: Vec<(i16, i16, u16, u16)> = reply
                .monitors
                .iter()
                .map(|m| (m.x, m.y, m.width, m.height))
                .collect();

            if mons.len() >= 2 {
                mons.sort_by_key(|m| m.0);
                let split_x = mons[1].0;
                let total_width = (mons[1].0 + mons[1].2 as i16).max(2720);
                return MonitorLayout {
                    split_x,
                    total_width,
                };
            }
        }

        default_layout
    }
}

fn is_locked() -> bool {
    Path::new(LOCK_FILE).exists()
}

fn set_lock() {
    let _ = fs::write(LOCK_FILE, b"1");
}

fn release_lock() {
    let _ = fs::remove_file(LOCK_FILE);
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

fn get_window_type(conn: &RustConnection, atoms: &Atoms, win: Window) -> Option<Atom> {
    if let Ok(prop) = conn.get_property(
        false,
        win,
        atoms.net_wm_window_type,
        AtomEnum::ATOM,
        0,
        10,
    ) {
        if let Ok(reply) = prop.reply() {
            if reply.format == 32 {
                if let Some(atom) = reply.value32().and_then(|mut it| it.next()) {
                    return Some(atom);
                }
            }
        }
    }
    None
}

fn is_maximizable_window(conn: &RustConnection, atoms: &Atoms, win: Window) -> bool {
    // 1. Check transient_for (if it has transient_for, it is a dialog or popup)
    if let Ok(prop) = conn.get_property(
        false,
        win,
        atoms.wm_transient_for,
        AtomEnum::WINDOW,
        0,
        1,
    ) {
        if let Ok(reply) = prop.reply() {
            if reply.format == 32 && reply.value.len() >= 4 {
                if let Some(transient) = reply.value32().and_then(|mut it| it.next()) {
                    if transient != 0 {
                        return false;
                    }
                }
            }
        }
    }

    // 2. Check window type
    if let Some(wtype) = get_window_type(conn, atoms, win) {
        if wtype == atoms.net_wm_window_type_dialog
            || wtype == atoms.net_wm_window_type_dock
            || wtype == atoms.net_wm_window_type_desktop
            || wtype == atoms.net_wm_window_type_toolbar
            || wtype == atoms.net_wm_window_type_menu
            || wtype == atoms.net_wm_window_type_utility
            || wtype == atoms.net_wm_window_type_splash
            || wtype == atoms.net_wm_window_type_notification
        {
            return false;
        }
    }

    // 3. Check WM_NORMAL_HINTS for fixed size
    if let Ok(prop) = conn.get_property(
        false,
        win,
        AtomEnum::WM_NORMAL_HINTS,
        AtomEnum::WM_SIZE_HINTS,
        0,
        18,
    ) {
        if let Ok(reply) = prop.reply() {
            if reply.format == 32 {
                let hints: Vec<i32> = reply
                    .value32()
                    .map(|it| it.map(|x| x as i32).collect())
                    .unwrap_or_default();
                if hints.len() >= 9 {
                    let flags = hints[0] as u32;
                    let p_max_size = 1 << 5; // 32
                    if (flags & p_max_size) != 0 {
                        let min_w = hints[5];
                        let min_h = hints[6];
                        let max_w = hints[7];
                        let max_h = hints[8];
                        if max_w > 0 && max_w == min_w && max_h == min_h {
                            return false;
                        }
                    }
                }
            }
        }
    }

    // 4. Check allowed actions if present
    if let Ok(prop) = conn.get_property(
        false,
        win,
        atoms.net_wm_allowed_actions,
        AtomEnum::ATOM,
        0,
        20,
    ) {
        if let Ok(reply) = prop.reply() {
            if reply.format == 32 && reply.value.len() >= 4 {
                let actions: Vec<Atom> = reply
                    .value32()
                    .map(|it| it.collect())
                    .unwrap_or_default();
                if !actions.is_empty() {
                    let can_max = actions.contains(&atoms.net_wm_action_maximize_horz)
                        || actions.contains(&atoms.net_wm_action_maximize_vert);
                    if !can_max {
                        return false;
                    }
                }
            }
        }
    }

    true
}

fn get_window_state(conn: &RustConnection, atoms: &Atoms, win: Window) -> (bool, bool, bool) {
    // Returns (is_maximized, is_minimized, is_fullscreen)
    let mut is_max_h = false;
    let mut is_max_v = false;
    let mut is_min = false;
    let mut is_full = false;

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
                    for atom in states {
                        if atom == atoms.net_wm_state_maximized_horz {
                            is_max_h = true;
                        } else if atom == atoms.net_wm_state_maximized_vert {
                            is_max_v = true;
                        } else if atom == atoms.net_wm_state_hidden {
                            is_min = true;
                        } else if atom == atoms.net_wm_state_fullscreen {
                            is_full = true;
                        }
                    }
                }
            }
        }
    }

    (is_max_h && is_max_v, is_min, is_full)
}

fn send_net_wm_state(
    conn: &RustConnection,
    atoms: &Atoms,
    root: Window,
    win: Window,
    action: u32, // 0: remove, 1: add, 2: toggle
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

fn maximize_window(conn: &RustConnection, atoms: &Atoms, root: Window, win: Window) {
    send_net_wm_state(
        conn,
        atoms,
        root,
        win,
        1, // _NET_WM_STATE_ADD
        atoms.net_wm_state_maximized_horz,
        atoms.net_wm_state_maximized_vert,
    );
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

fn finalize_window_placement(
    conn: &RustConnection,
    atoms: &Atoms,
    root: Window,
    win: Window,
    target_mon: u8,
    curr_x: i16,
    curr_y: i16,
    flicked: bool,
    layout: &MonitorLayout,
) {
    set_lock();
    let top_frame = find_top_level_frame(conn, root, win);

    if target_mon == 1 {
        if flicked && curr_x < layout.split_x {
            let new_x = layout.split_x + 50;
            let _ = conn.configure_window(top_frame, &ConfigureWindowAux::new().x(new_x as i32).y(50));
            let warp_x = (curr_x + layout.split_x).min(layout.total_width);
            let _ = conn.warp_pointer(x11rb::NONE, root, 0, 0, 0, 0, warp_x, curr_y);
            let _ = conn.flush();
            thread::sleep(Duration::from_millis(50));
        }
    } else {
        if flicked && curr_x >= layout.split_x {
            let _ = conn.configure_window(top_frame, &ConfigureWindowAux::new().x(50).y(50));
            let warp_x = (curr_x - layout.split_x).max(10);
            let _ = conn.warp_pointer(x11rb::NONE, root, 0, 0, 0, 0, warp_x, curr_y);
            let _ = conn.flush();
            thread::sleep(Duration::from_millis(50));
        }
    }

    maximize_window(conn, atoms, root, win);
    activate_window(conn, atoms, root, win);

    release_lock();
}

fn poll_drag(
    conn: &RustConnection,
    atoms: &Atoms,
    root: Window,
    win: Window,
    start_x: i16,
    start_y: i16,
    start_mon: u8,
    layout: &MonitorLayout,
) {
    let mut moved_enough = false;
    loop {
        if is_locked() {
            thread::sleep(Duration::from_millis(25));
            continue;
        }

        let pointer = match conn.query_pointer(root) {
            Ok(cookie) => match cookie.reply() {
                Ok(reply) => reply,
                Err(_) => break,
            },
            Err(_) => break,
        };

        let btn_down = u16::from(pointer.mask) & u16::from(KeyButMask::BUTTON1) != 0;
        let dx = pointer.root_x - start_x;
        let dy = pointer.root_y - start_y;
        if dx.abs() >= DRAG_THRESHOLD || dy.abs() >= DRAG_THRESHOLD {
            moved_enough = true;
        }

        if btn_down {
            thread::sleep(Duration::from_millis(25));
            continue;
        }

        // Button released! Drag complete
        let curr_x = pointer.root_x;
        let curr_y = pointer.root_y;

        if !is_maximizable_window(conn, atoms, win) {
            break;
        }

        let (_, is_min, _) = get_window_state(conn, atoms, win);
        if is_min {
            break;
        }

        let end_mon = if curr_x < layout.split_x { 0 } else { 1 };
        let other_mon = if start_mon == 0 { 1 } else { 0 };

        let (target_mon, flicked) = if moved_enough || end_mon != start_mon {
            (other_mon, end_mon == start_mon)
        } else {
            (start_mon, false)
        };

        finalize_window_placement(conn, atoms, root, win, target_mon, curr_x, curr_y, flicked, layout);
        break;
    }
}

fn handle_window_unmaximized(
    conn: &RustConnection,
    atoms: &Atoms,
    root: Window,
    win: Window,
    layout: &MonitorLayout,
) {
    if is_locked() {
        return;
    }

    ensure_window_can_move(conn, atoms, win);

    if !is_maximizable_window(conn, atoms, win) {
        return;
    }

    let (is_max, is_min, is_full) = get_window_state(conn, atoms, win);
    if is_max || is_min || is_full {
        return;
    }

    // Window is unmaximized! Check pointer
    let pointer = match conn.query_pointer(root) {
        Ok(c) => match c.reply() {
            Ok(r) => r,
            Err(_) => return,
        },
        Err(_) => return,
    };

    let btn_down = u16::from(pointer.mask) & u16::from(KeyButMask::BUTTON1) != 0;
    if btn_down {
        // Dragging in progress!
        let start_x = pointer.root_x;
        let start_y = pointer.root_y;
        let start_mon = if start_x < layout.split_x { 0 } else { 1 };
        poll_drag(conn, atoms, root, win, start_x, start_y, start_mon, layout);
    } else {
        // Mouse is NOT held down, but window was unmaximized:
        // Maximize immediately!
        maximize_window(conn, atoms, root, win);
    }
}

fn try_maximize_new_window(
    conn: &RustConnection,
    atoms: &Atoms,
    root: Window,
    win: Window,
    retries: u8,
) {
    if is_locked() {
        return;
    }

    ensure_window_can_move(conn, atoms, win);

    if is_maximizable_window(conn, atoms, win) {
        let (is_max, is_min, is_full) = get_window_state(conn, atoms, win);
        if !is_max && !is_min && !is_full {
            maximize_window(conn, atoms, root, win);
            if retries > 0 {
                thread::sleep(Duration::from_millis(60));
                try_maximize_new_window(conn, atoms, root, win, retries - 1);
            }
        }
    }
}

fn get_client_list(conn: &RustConnection, atoms: &Atoms, root: Window) -> Vec<Window> {
    if let Ok(prop) = conn.get_property(
        false,
        root,
        atoms.net_client_list,
        AtomEnum::WINDOW,
        0,
        1024,
    ) {
        if let Ok(reply) = prop.reply() {
            if reply.format == 32 {
                if let Some(list) = reply.value32() {
                    return list.collect();
                }
            }
        }
    }
    Vec::new()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (conn, screen_num) = RustConnection::connect(None)?;
    let screen = &conn.setup().roots[screen_num];
    let root = screen.root;

    let atoms = Atoms::new(&conn)?;
    let mut layout = MonitorLayout::detect(&conn, root);

    // Select substructure notify and property changes on root
    let root_mask = EventMask::SUBSTRUCTURE_NOTIFY | EventMask::PROPERTY_CHANGE;
    conn.change_window_attributes(root, &x11rb::protocol::xproto::ChangeWindowAttributesAux::new().event_mask(root_mask))?;
    conn.flush()?;

    let mut tracked: HashSet<Window> = HashSet::new();

    // Initial pass over existing windows
    let existing = get_client_list(&conn, &atoms, root);
    for win in existing {
        tracked.insert(win);
        let win_mask = EventMask::PROPERTY_CHANGE | EventMask::STRUCTURE_NOTIFY;
        let _ = conn.change_window_attributes(win, &x11rb::protocol::xproto::ChangeWindowAttributesAux::new().event_mask(win_mask));
        try_maximize_new_window(&conn, &atoms, root, win, 3);
    }
    let _ = conn.flush();

    // Event loop
    loop {
        let event = match conn.wait_for_event() {
            Ok(ev) => ev,
            Err(e) => {
                eprintln!("X11 connection error: {:?}", e);
                thread::sleep(Duration::from_millis(500));
                continue;
            }
        };

        match event {
            x11rb::protocol::Event::PropertyNotify(ev) => {
                if ev.window == root {
                    if ev.atom == atoms.net_client_list {
                        // Refresh client list
                        let current = get_client_list(&conn, &atoms, root);
                        for win in current {
                            if tracked.insert(win) {
                                let win_mask = EventMask::PROPERTY_CHANGE | EventMask::STRUCTURE_NOTIFY;
                                let _ = conn.change_window_attributes(win, &x11rb::protocol::xproto::ChangeWindowAttributesAux::new().event_mask(win_mask));
                                try_maximize_new_window(&conn, &atoms, root, win, 3);
                            }
                        }
                    }
                } else if ev.atom == atoms.net_wm_state {
                    // Check if state transitioned to unmaximized
                    handle_window_unmaximized(&conn, &atoms, root, ev.window, &layout);
                }
            }
            x11rb::protocol::Event::CreateNotify(ev) => {
                let win = ev.window;
                if tracked.insert(win) {
                    let win_mask = EventMask::PROPERTY_CHANGE | EventMask::STRUCTURE_NOTIFY;
                    let _ = conn.change_window_attributes(win, &x11rb::protocol::xproto::ChangeWindowAttributesAux::new().event_mask(win_mask));
                }
            }
            x11rb::protocol::Event::MapNotify(ev) => {
                let win = ev.window;
                if tracked.insert(win) {
                    let win_mask = EventMask::PROPERTY_CHANGE | EventMask::STRUCTURE_NOTIFY;
                    let _ = conn.change_window_attributes(win, &x11rb::protocol::xproto::ChangeWindowAttributesAux::new().event_mask(win_mask));
                }
                try_maximize_new_window(&conn, &atoms, root, win, 3);
            }
            x11rb::protocol::Event::DestroyNotify(ev) => {
                tracked.remove(&ev.window);
            }
            x11rb::protocol::Event::UnmapNotify(_) => {}
            x11rb::protocol::Event::ConfigureNotify(ev) => {
                // Root window configure notify (e.g. resolution change)
                if ev.window == root {
                    layout = MonitorLayout::detect(&conn, root);
                }
            }
            _ => {}
        }
    }
}
