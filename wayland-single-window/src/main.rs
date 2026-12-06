use std::collections::HashMap;
use std::os::fd::AsFd;
use std::os::unix::io::AsRawFd;
use std::time::{Duration, Instant};

use cosmic_protocols::toplevel_info::v1::client::{
    zcosmic_toplevel_handle_v1, zcosmic_toplevel_info_v1,
};
use cosmic_protocols::toplevel_management::v1::client::zcosmic_toplevel_manager_v1;
use wayland_client::protocol::{wl_output, wl_registry};
use wayland_client::{event_created_child, Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1, ext_foreign_toplevel_list_v1,
};
use wayland_protocols::ext::workspace::v1::client::{
    ext_workspace_group_handle_v1, ext_workspace_handle_v1, ext_workspace_manager_v1,
};

/// Desplazamiento mínimo (en píxeles) al arrastrar una ventana desmaximizada
/// para hacerla saltar a la otra pantalla.
const DRAG_JUMP_THRESHOLD_PX: i32 = 12;

/// Tiempo de espera antes de re-maximizar en la misma pantalla si perdió el estado
/// maximizado sin ser arrastrada.
const UNMAXIMIZED_REMAXIMIZE_DELAY: Duration = Duration::from_millis(150);

/// Cooldown tras saltar de pantalla para evitar rebotes por eventos residuales.
const JUMP_COOLDOWN: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToplevelState {
    Maximized,
    Minimized,
    Activated,
    Fullscreen,
    Sticky,
}

#[derive(Debug, Clone, Copy, Default)]
struct Rect {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Default)]
struct OutputInfo {
    name: Option<String>,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[derive(Debug, Clone, Default)]
struct WorkspaceGroupInfo {
    outputs: Vec<wl_output::WlOutput>,
    workspaces: Vec<ext_workspace_handle_v1::ExtWorkspaceHandleV1>,
}

#[derive(Debug, Clone, Default)]
struct WorkspaceInfo {
    active: bool,
}

#[derive(Debug)]
struct ToplevelData {
    foreign_handle: ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1,
    cosmic_handle: Option<zcosmic_toplevel_handle_v1::ZcosmicToplevelHandleV1>,
    title: Option<String>,
    app_id: Option<String>,
    outputs: Vec<wl_output::WlOutput>,
    workspaces: Vec<ext_workspace_handle_v1::ExtWorkspaceHandleV1>,
    states: Vec<ToplevelState>,
    geometries: HashMap<u32, Rect>,

    initialized: bool,
    was_maximized: bool,
    maximized_anchor: Option<(u32, Rect)>,
    unmaximized_since: Option<Instant>,
    last_jump: Option<Instant>,
    last_maximize_req: Option<Instant>,
}

impl ToplevelData {
    fn new(foreign_handle: ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1) -> Self {
        Self {
            foreign_handle,
            cosmic_handle: None,
            title: None,
            app_id: None,
            outputs: Vec::new(),
            workspaces: Vec::new(),
            states: Vec::new(),
            geometries: HashMap::new(),
            initialized: false,
            was_maximized: false,
            maximized_anchor: None,
            unmaximized_since: None,
            last_jump: None,
            last_maximize_req: None,
        }
    }

    fn is_maximized(&self) -> bool {
        self.states.contains(&ToplevelState::Maximized)
    }

    fn is_minimized(&self) -> bool {
        self.states.contains(&ToplevelState::Minimized)
    }

    fn is_fullscreen(&self) -> bool {
        self.states.contains(&ToplevelState::Fullscreen)
    }

    fn in_jump_cooldown(&self, now: Instant) -> bool {
        self.last_jump
            .map(|t| now.duration_since(t) < JUMP_COOLDOWN)
            .unwrap_or(false)
    }

    fn in_maximize_cooldown(&self, now: Instant) -> bool {
        self.last_maximize_req
            .map(|t| now.duration_since(t) < Duration::from_millis(120))
            .unwrap_or(false)
    }
}

#[derive(Default)]
struct AppState {
    toplevel_list: Option<ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1>,
    toplevel_info: Option<zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1>,
    toplevel_manager: Option<zcosmic_toplevel_manager_v1::ZcosmicToplevelManagerV1>,
    workspace_manager: Option<ext_workspace_manager_v1::ExtWorkspaceManagerV1>,

    outputs: Vec<(wl_output::WlOutput, OutputInfo)>,
    workspace_groups: Vec<(
        ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1,
        WorkspaceGroupInfo,
    )>,
    workspaces: Vec<(
        ext_workspace_handle_v1::ExtWorkspaceHandleV1,
        WorkspaceInfo,
    )>,
    toplevels: Vec<ToplevelData>,
}

impl AppState {
    fn find_toplevel_by_foreign_mut(
        &mut self,
        handle: &ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1,
    ) -> Option<&mut ToplevelData> {
        self.toplevels.iter_mut().find(|t| &t.foreign_handle == handle)
    }

    fn choose_other_output(
        &self,
        current_output: &wl_output::WlOutput,
        dx: i32,
        dy: i32,
    ) -> Option<wl_output::WlOutput> {
        if self.outputs.len() < 2 {
            return None;
        }

        let current_idx = self
            .outputs
            .iter()
            .position(|(o, _)| o == current_output)
            .unwrap_or(0);

        if self.outputs.len() == 2 {
            let other_idx = if current_idx == 0 { 1 } else { 0 };
            return Some(self.outputs[other_idx].0.clone());
        }

        // Con 3 o más pantallas, priorizar la dirección del arrastre si hay movimiento claro.
        let cur_info = &self.outputs[current_idx].1;
        let cur_cx = cur_info.x + cur_info.w / 2;
        let cur_cy = cur_info.y + cur_info.h / 2;

        if dx != 0 || dy != 0 {
            let mut best: Option<(i64, usize)> = None;
            for (idx, (_, info)) in self.outputs.iter().enumerate() {
                if idx == current_idx {
                    continue;
                }
                let ocx = info.x + info.w / 2;
                let ocy = info.y + info.h / 2;
                let vx = (ocx - cur_cx) as i64;
                let vy = (ocy - cur_cy) as i64;
                let dot = vx * (dx as i64) + vy * (dy as i64);
                if dot > 0 {
                    let dist2 = vx * vx + vy * vy;
                    // Mayor alineación / menor distancia
                    let score = dot * 1000 / (dist2.max(1));
                    if best.map(|(b, _)| score > b).unwrap_or(true) {
                        best = Some((score, idx));
                    }
                }
            }
            if let Some((_, idx)) = best {
                return Some(self.outputs[idx].0.clone());
            }
        }

        let next_idx = (current_idx + 1) % self.outputs.len();
        Some(self.outputs[next_idx].0.clone())
    }

    fn active_workspace_for_output(
        &self,
        output: &wl_output::WlOutput,
    ) -> Option<ext_workspace_handle_v1::ExtWorkspaceHandleV1> {
        for (_, group) in &self.workspace_groups {
            if group.outputs.iter().any(|o| o == output) {
                for ws in &group.workspaces {
                    if let Some((_, info)) = self.workspaces.iter().find(|(w, _)| w == ws) {
                        if info.active {
                            return Some(ws.clone());
                        }
                    }
                }
                if let Some(first) = group.workspaces.first() {
                    return Some(first.clone());
                }
            }
        }
        // Fallback: primer workspace activo global
        self.workspaces
            .iter()
            .find(|(_, info)| info.active)
            .or_else(|| self.workspaces.first())
            .map(|(w, _)| w.clone())
    }

    fn request_maximize(&mut self, idx: usize) {
        let Some(manager) = self.toplevel_manager.as_ref() else {
            return;
        };
        let now = Instant::now();
        let tl = &mut self.toplevels[idx];
        if tl.is_maximized() || tl.is_fullscreen() || tl.is_minimized() {
            return;
        }
        if tl.in_maximize_cooldown(now) {
            return;
        }
        if let Some(cosmic) = tl.cosmic_handle.as_ref() {
            manager.set_maximized(cosmic);
            tl.last_maximize_req = Some(now);
        }
    }

    fn process_toplevel_idx(&mut self, idx: usize) {
        let now = Instant::now();
        let (is_init, is_max, is_min, is_fs, was_max, in_cd) = {
            let tl = &self.toplevels[idx];
            (
                tl.initialized,
                tl.is_maximized(),
                tl.is_minimized(),
                tl.is_fullscreen(),
                tl.was_maximized,
                tl.in_jump_cooldown(now),
            )
        };

        if !is_init {
            return;
        }

        if is_min || is_fs {
            self.toplevels[idx].unmaximized_since = None;
            return;
        }

        if is_max {
            let tl = &mut self.toplevels[idx];
            tl.was_maximized = true;
            tl.unmaximized_since = None;
            if let Some(out) = tl.outputs.first() {
                let oid = out.id().protocol_id();
                if let Some(rect) = tl.geometries.get(&oid).copied() {
                    tl.maximized_anchor = Some((oid, rect));
                }
            }
            return;
        }

        // No está maximizada (ni minimizada, ni fullscreen)
        if !was_max || in_cd {
            // Ventana recién abierta (o recién saltó): asegurar que se maximice.
            self.request_maximize(idx);
            return;
        }

        // Estaba maximizada y acaba de perder el estado Maximized.
        // Verificamos si ya se movió respecto a su ancla maximizada.
        let jump_target = {
            let tl = &self.toplevels[idx];
            if let Some((anchor_oid, anchor_rect)) = tl.maximized_anchor {
                if let Some(cur_rect) = tl.geometries.get(&anchor_oid) {
                    let dx = cur_rect.x - anchor_rect.x;
                    let dy = cur_rect.y - anchor_rect.y;
                    if dx.abs() >= DRAG_JUMP_THRESHOLD_PX || dy.abs() >= DRAG_JUMP_THRESHOLD_PX {
                        let cur_output = tl
                            .outputs
                            .iter()
                            .find(|o| o.id().protocol_id() == anchor_oid)
                            .or_else(|| tl.outputs.first());
                        cur_output.and_then(|o| self.choose_other_output(o, dx, dy))
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        };

        if let Some(target_output) = jump_target {
            if let (Some(manager), Some(target_ws)) = (
                self.toplevel_manager.as_ref(),
                self.active_workspace_for_output(&target_output),
            ) {
                let tl = &mut self.toplevels[idx];
                if let Some(cosmic) = tl.cosmic_handle.as_ref() {
                    manager.move_to_ext_workspace(cosmic, &target_ws, &target_output);
                    manager.set_maximized(cosmic);
                    tl.last_jump = Some(now);
                    tl.last_maximize_req = Some(now);
                    tl.unmaximized_since = None;
                    tl.maximized_anchor = None;
                    tl.was_maximized = false;
                }
                return;
            }
        }

        // Aún no se ha movido lo suficiente: iniciar temporizador por si solo se desmaximizó sin arrastrar.
        if self.toplevels[idx].unmaximized_since.is_none() {
            self.toplevels[idx].unmaximized_since = Some(now);
        }
    }

    fn check_timeouts(&mut self) -> Option<Duration> {
        let now = Instant::now();
        let mut min_remaining: Option<Duration> = None;
        let mut to_remaximize = Vec::new();

        for (idx, tl) in self.toplevels.iter().enumerate() {
            if let Some(since) = tl.unmaximized_since {
                let elapsed = now.duration_since(since);
                if elapsed >= UNMAXIMIZED_REMAXIMIZE_DELAY {
                    to_remaximize.push(idx);
                } else {
                    let rem = UNMAXIMIZED_REMAXIMIZE_DELAY - elapsed;
                    min_remaining = Some(match min_remaining {
                        Some(m) => m.min(rem),
                        None => rem,
                    });
                }
            }
        }

        for idx in to_remaximize {
            self.toplevels[idx].unmaximized_since = None;
            self.request_maximize(idx);
        }

        min_remaining
    }
}

impl Dispatch<wl_registry::WlRegistry, ()> for AppState {
    fn event(
        state: &mut Self,
        registry: &wl_registry::WlRegistry,
        event: wl_registry::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = event
        {
            match interface.as_str() {
                "wl_output" => {
                    let v = version.min(4);
                    let out = registry.bind::<wl_output::WlOutput, _, _>(name, v, qh, ());
                    state.outputs.push((out, OutputInfo::default()));
                }
                "ext_foreign_toplevel_list_v1" => {
                    let v = version.min(1);
                    state.toplevel_list = Some(
                        registry.bind::<ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1, _, _>(
                            name, v, qh, (),
                        ),
                    );
                }
                "zcosmic_toplevel_info_v1" => {
                    let v = version.min(3);
                    state.toplevel_info = Some(
                        registry.bind::<zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1, _, _>(
                            name, v, qh, (),
                        ),
                    );
                }
                "zcosmic_toplevel_manager_v1" => {
                    let v = version.min(4);
                    state.toplevel_manager = Some(
                        registry.bind::<zcosmic_toplevel_manager_v1::ZcosmicToplevelManagerV1, _, _>(
                            name, v, qh, (),
                        ),
                    );
                }
                "ext_workspace_manager_v1" => {
                    let v = version.min(1);
                    state.workspace_manager = Some(
                        registry.bind::<ext_workspace_manager_v1::ExtWorkspaceManagerV1, _, _>(
                            name, v, qh, (),
                        ),
                    );
                }
                _ => {}
            }
        } else if let wl_registry::Event::GlobalRemove { name: _ } = event {
            // wl_output removals are handled if needed; kept minimal here.
        }
    }
}

impl Dispatch<wl_output::WlOutput, ()> for AppState {
    fn event(
        state: &mut Self,
        output: &wl_output::WlOutput,
        event: wl_output::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some((_, info)) = state.outputs.iter_mut().find(|(o, _)| o == output) else {
            return;
        };
        match event {
            wl_output::Event::Geometry { x, y, .. } => {
                info.x = x;
                info.y = y;
            }
            wl_output::Event::Mode { flags, width, height, .. } => {
                if let wayland_client::WEnum::Value(f) = flags {
                    if f.contains(wl_output::Mode::Current) {
                        info.w = width;
                        info.h = height;
                    }
                }
            }
            wl_output::Event::Name { name } => {
                info.name = Some(name);
            }
            _ => {}
        }
    }
}

impl Dispatch<ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1, ()> for AppState {
    fn event(
        state: &mut Self,
        _: &ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1,
        event: ext_foreign_toplevel_list_v1::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        if let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = event {
            let mut data = ToplevelData::new(toplevel.clone());
            if let Some(info) = state.toplevel_info.as_ref() {
                let cosmic = info.get_cosmic_toplevel(&toplevel, qh, ());
                data.cosmic_handle = Some(cosmic);
            }
            state.toplevels.push(data);
        }
    }

    event_created_child!(
        AppState,
        ext_foreign_toplevel_list_v1::ExtForeignToplevelListV1,
        [
            ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1, ()),
        ]
    );
}

impl Dispatch<ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1, ()> for AppState {
    fn event(
        state: &mut Self,
        handle: &ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1,
        event: ext_foreign_toplevel_handle_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_foreign_toplevel_handle_v1::Event::Title { title } => {
                if let Some(tl) = state.find_toplevel_by_foreign_mut(handle) {
                    tl.title = Some(title);
                }
            }
            ext_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                if let Some(tl) = state.find_toplevel_by_foreign_mut(handle) {
                    tl.app_id = Some(app_id);
                }
            }
            ext_foreign_toplevel_handle_v1::Event::Done => {
                if let Some(idx) = state
                    .toplevels
                    .iter()
                    .position(|t| &t.foreign_handle == handle)
                {
                    state.toplevels[idx].initialized = true;
                    state.process_toplevel_idx(idx);
                }
            }
            ext_foreign_toplevel_handle_v1::Event::Closed => {
                if let Some(idx) = state
                    .toplevels
                    .iter()
                    .position(|t| &t.foreign_handle == handle)
                {
                    let tl = state.toplevels.remove(idx);
                    if let Some(cosmic) = tl.cosmic_handle {
                        cosmic.destroy();
                    }
                    tl.foreign_handle.destroy();
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1, ()> for AppState {
    fn event(
        state: &mut Self,
        _: &zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1,
        event: zcosmic_toplevel_info_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zcosmic_toplevel_info_v1::Event::Done = event {
            for idx in 0..state.toplevels.len() {
                if state.toplevels[idx].initialized {
                    state.process_toplevel_idx(idx);
                }
            }
        }
    }

    event_created_child!(
        AppState,
        zcosmic_toplevel_info_v1::ZcosmicToplevelInfoV1,
        [
            zcosmic_toplevel_info_v1::EVT_TOPLEVEL_OPCODE => (zcosmic_toplevel_handle_v1::ZcosmicToplevelHandleV1, ()),
        ]
    );
}

impl Dispatch<zcosmic_toplevel_handle_v1::ZcosmicToplevelHandleV1, ()> for AppState {
    fn event(
        state: &mut Self,
        handle: &zcosmic_toplevel_handle_v1::ZcosmicToplevelHandleV1,
        event: zcosmic_toplevel_handle_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let Some(idx) = state
            .toplevels
            .iter()
            .position(|t| t.cosmic_handle.as_ref() == Some(handle))
        else {
            return;
        };

        match event {
            zcosmic_toplevel_handle_v1::Event::OutputEnter { output } => {
                let tl = &mut state.toplevels[idx];
                if !tl.outputs.contains(&output) {
                    tl.outputs.push(output);
                }
            }
            zcosmic_toplevel_handle_v1::Event::OutputLeave { output } => {
                let oid = output.id().protocol_id();
                let tl = &mut state.toplevels[idx];
                tl.outputs.retain(|o| o != &output);
                tl.geometries.remove(&oid);
            }
            zcosmic_toplevel_handle_v1::Event::ExtWorkspaceEnter { workspace } => {
                let tl = &mut state.toplevels[idx];
                if !tl.workspaces.contains(&workspace) {
                    tl.workspaces.push(workspace);
                }
            }
            zcosmic_toplevel_handle_v1::Event::ExtWorkspaceLeave { workspace } => {
                state.toplevels[idx]
                    .workspaces
                    .retain(|w| w != &workspace);
            }
            zcosmic_toplevel_handle_v1::Event::State { state: raw_state } => {
                let parsed: Vec<ToplevelState> = raw_state
                    .chunks_exact(4)
                    .filter_map(|c| {
                        let val = u32::from_ne_bytes([c[0], c[1], c[2], c[3]]);
                        match val {
                            0 => Some(ToplevelState::Maximized),
                            1 => Some(ToplevelState::Minimized),
                            2 => Some(ToplevelState::Activated),
                            3 => Some(ToplevelState::Fullscreen),
                            4 => Some(ToplevelState::Sticky),
                            _ => None,
                        }
                    })
                    .collect();
                state.toplevels[idx].states = parsed;
                state.process_toplevel_idx(idx);
            }
            zcosmic_toplevel_handle_v1::Event::Geometry {
                output,
                x,
                y,
                width: _,
                height: _,
            } => {
                let oid = output.id().protocol_id();
                state.toplevels[idx].geometries.insert(oid, Rect { x, y });
                state.process_toplevel_idx(idx);
            }
            _ => {}
        }
    }
}

impl Dispatch<zcosmic_toplevel_manager_v1::ZcosmicToplevelManagerV1, ()> for AppState {
    fn event(
        _: &mut Self,
        _: &zcosmic_toplevel_manager_v1::ZcosmicToplevelManagerV1,
        _: zcosmic_toplevel_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ext_workspace_manager_v1::ExtWorkspaceManagerV1, ()> for AppState {
    fn event(
        state: &mut Self,
        _: &ext_workspace_manager_v1::ExtWorkspaceManagerV1,
        event: ext_workspace_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_workspace_manager_v1::Event::WorkspaceGroup { workspace_group } => {
                state
                    .workspace_groups
                    .push((workspace_group, WorkspaceGroupInfo::default()));
            }
            ext_workspace_manager_v1::Event::Workspace { workspace } => {
                state.workspaces.push((workspace, WorkspaceInfo::default()));
            }
            _ => {}
        }
    }

    event_created_child!(
        AppState,
        ext_workspace_manager_v1::ExtWorkspaceManagerV1,
        [
            ext_workspace_manager_v1::EVT_WORKSPACE_GROUP_OPCODE => (ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1, ()),
            ext_workspace_manager_v1::EVT_WORKSPACE_OPCODE => (ext_workspace_handle_v1::ExtWorkspaceHandleV1, ()),
        ]
    );
}

impl Dispatch<ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1, ()> for AppState {
    fn event(
        state: &mut Self,
        group: &ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1,
        event: ext_workspace_group_handle_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_workspace_group_handle_v1::Event::OutputEnter { output } => {
                if let Some((_, info)) = state.workspace_groups.iter_mut().find(|(g, _)| g == group)
                {
                    if !info.outputs.contains(&output) {
                        info.outputs.push(output);
                    }
                }
            }
            ext_workspace_group_handle_v1::Event::OutputLeave { output } => {
                if let Some((_, info)) = state.workspace_groups.iter_mut().find(|(g, _)| g == group)
                {
                    info.outputs.retain(|o| o != &output);
                }
            }
            ext_workspace_group_handle_v1::Event::WorkspaceEnter { workspace } => {
                if let Some((_, info)) = state.workspace_groups.iter_mut().find(|(g, _)| g == group)
                {
                    if !info.workspaces.contains(&workspace) {
                        info.workspaces.push(workspace);
                    }
                }
            }
            ext_workspace_group_handle_v1::Event::WorkspaceLeave { workspace } => {
                if let Some((_, info)) = state.workspace_groups.iter_mut().find(|(g, _)| g == group)
                {
                    info.workspaces.retain(|w| w != &workspace);
                }
            }
            ext_workspace_group_handle_v1::Event::Removed => {
                state.workspace_groups.retain(|(g, _)| g != group);
                group.destroy();
            }
            _ => {}
        }
    }
}

impl Dispatch<ext_workspace_handle_v1::ExtWorkspaceHandleV1, ()> for AppState {
    fn event(
        state: &mut Self,
        ws: &ext_workspace_handle_v1::ExtWorkspaceHandleV1,
        event: ext_workspace_handle_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_workspace_handle_v1::Event::State { state: s } => {
                if let Some((_, info)) = state.workspaces.iter_mut().find(|(w, _)| w == ws) {
                    if let wayland_client::WEnum::Value(flags) = s {
                        info.active = flags.contains(ext_workspace_handle_v1::State::Active);
                    }
                }
            }
            ext_workspace_handle_v1::Event::Removed => {
                state.workspaces.retain(|(w, _)| w != ws);
                ws.destroy();
            }
            _ => {}
        }
    }
}

fn poll_fd(fd: i32, timeout_ms: i32) -> std::io::Result<bool> {
    let mut pfd = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    loop {
        let res = unsafe { libc::poll(&mut pfd as *mut libc::pollfd, 1, timeout_ms) };
        if res < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return Err(err);
        }
        return Ok(res > 0);
    }
}

fn main() {
    let conn = match Connection::connect_to_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error conectando a Wayland: {e}");
            std::process::exit(1);
        }
    };

    let display = conn.display();
    let mut event_queue = conn.new_event_queue::<AppState>();
    let qh = event_queue.handle();

    let mut state = AppState::default();
    display.get_registry(&qh, ());

    if let Err(e) = event_queue.roundtrip(&mut state) {
        eprintln!("Error en roundtrip inicial: {e}");
        std::process::exit(1);
    }

    if state.toplevel_list.is_none()
        || state.toplevel_info.is_none()
        || state.toplevel_manager.is_none()
    {
        eprintln!(
            "El compositor actual no expone los protocolos requeridos (ext_foreign_toplevel_list_v1, zcosmic_toplevel_info_v1, zcosmic_toplevel_manager_v1)."
        );
        std::process::exit(1);
    }

    // Segundo roundtrip para recibir eventos iniciales de toplevels y workspaces.
    if let Err(e) = event_queue.roundtrip(&mut state) {
        eprintln!("Error en segundo roundtrip: {e}");
        std::process::exit(1);
    }

    loop {
        if let Err(e) = event_queue.dispatch_pending(&mut state) {
            eprintln!("Error despachando eventos: {e}");
            break;
        }

        let timeout = state.check_timeouts();
        let timeout_ms = timeout
            .map(|d| d.as_millis().clamp(1, i32::MAX as u128) as i32)
            .unwrap_or(-1);

        if let Err(e) = conn.flush() {
            eprintln!("Error en flush: {e}");
            break;
        }

        if let Some(read_guard) = event_queue.prepare_read() {
            let fd = read_guard.connection_fd().as_fd().as_raw_fd();
            match poll_fd(fd, timeout_ms) {
                Ok(true) => {
                    if let Err(e) = read_guard.read() {
                        eprintln!("Error leyendo socket Wayland: {e}");
                        break;
                    }
                }
                Ok(false) => {
                    drop(read_guard);
                }
                Err(e) => {
                    eprintln!("Error en poll: {e}");
                    break;
                }
            }
        }
    }
}
