---
name: linux-desktop-services
description: >-
  Skill para diagnosticar, compilar, instalar y depurar los demonios y utilidades
  de escritorio del proyecto Sistema: xfce-auto-maximize, wayland-single-window,
  focus-or-launch, open-interactive-term, volume-sound, wacom-watcher,
  bing-wallpaper, move-to-other-monitor. Activar cuando el usuario reporta fallos
  en maximizado automático, salto entre monitores, sonido de volumen, mapeo de
  tableta Wacom, fondo de pantalla, o cualquier servicio de escritorio personalizado.
---

# Linux Desktop Services — Proyecto Sistema

Este skill documenta todos los demonios/utilidades de escritorio del usuario
y cómo diagnosticarlos, compilarlos e instalarlos.

## Inventario de servicios

| Componente | Binario en `~/.local/bin/` | Fuente | Entorno | Autostart/Servicio |
|---|---|---|---|---|
| **Auto-maximizar (XFCE)** | `xfce-auto-maximize` | `../xfce-auto-maximize/` | XFCE X11 | `.desktop` con `OnlyShowIn=XFCE;` |
| **Single Window (COSMIC)** | `wayland-single-window` | `wayland-single-window/` | COSMIC Wayland | systemd user + `.desktop` con `OnlyShowIn=COSMIC;` |
| **Focus or Launch** | `focus-or-launch` | `focus-or-launch/` | XFCE X11 | atajos de teclado xfce4 |
| **Open Interactive Term** | `open-interactive-term` | `open-interactive-term/` | Ambos | atajos de teclado |
| **Volume Sound** | `volume-sound` | `volume-sound/` | Ambos | systemd user (`volume-sound.service`) |
| **Wacom Watcher** | `wacom-watcher` | (externo) | Ambos | systemd user (`wacom-watcher.service`) |
| **Bing Wallpaper** | `bing-wallpaper` | (externo) | Ambos | systemd timer (`bing-wallpaper.timer`) |
| **Move to Other Monitor** | `move-to-other-monitor` | (compilado) | XFCE X11 | atajos de teclado |

## Entorno dual: XFCE X11 / COSMIC Wayland

El usuario tiene dos sesiones de escritorio configuradas. Siempre verificar cuál
está activa antes de diagnosticar:

```bash
echo "DESKTOP=$XDG_CURRENT_DESKTOP SESSION=$XDG_SESSION_TYPE"
```

- **XFCE X11**: Usa `xfce-auto-maximize`, `focus-or-launch`, `move-to-other-monitor`, xfwm4
- **COSMIC Wayland**: Usa `wayland-single-window`, protocolos `zcosmic_toplevel_*`

## Layout de monitores

El usuario tiene dos monitores:
- **DP-1** (externo): 1360×768 en posición (0,0) — izquierda
- **eDP-1** (laptop): 1366×768 en posición (1360,0) — derecha

El `split_x` para xfce-auto-maximize es `1360`. Verificar con:
```bash
xrandr --listmonitors
```

## Compilar e instalar un componente

Todos los componentes Rust siguen el mismo patrón:

```bash
cd /home/sergio/Documentos/Proyectos/Sistema/<componente>  # o ../xfce-auto-maximize
cargo build --release
cp target/release/<binario> ~/.local/bin/<binario>
```

## Diagnóstico rápido (checklist)

1. `pgrep -af <binario>` — ¿Está corriendo?
2. `ls ~/.config/autostart/*<nombre>*` — ¿Tiene .desktop?
3. `systemctl --user status <nombre>` — ¿Está habilitado como servicio?
4. `cat ~/.config/autostart/<nombre>.desktop` — ¿El `OnlyShowIn=` coincide con la sesión activa?
5. `timeout 2 ~/.local/bin/<binario> 2>&1` — ¿Arranca sin errores?
6. `ls /dev/shm/.*` — ¿Hay lock files huérfanos? (ej: `/dev/shm/.xfce_moving_window`)

## Archivos clave de configuración

- **Autostart**: `~/.config/autostart/`
- **Servicios systemd user**: `~/.config/systemd/user/`
- **Atajos XFCE**: `~/.config/xfce4/xfconf/xfce-perchannel-xml/xfce4-keyboard-shortcuts.xml`
- **Config xfwm4**: `~/.config/xfce4/xfconf/xfce-perchannel-xml/xfwm4.xml`
- **Lock files**: `/dev/shm/.xfce_moving_window`

## Notas importantes

- El `.desktop` de `wayland-single-window` tiene `OnlyShowIn=COSMIC;` y NO debe
  ejecutarse en XFCE.
- El `.desktop` de `xfce-auto-maximize` tiene `OnlyShowIn=XFCE;` y NO debe
  ejecutarse en COSMIC.
- `xfce-auto-maximize` usa un archivo lock en `/dev/shm/.xfce_moving_window`
  durante operaciones de drag. Si el demonio crashea durante un drag, ese archivo
  puede quedar huérfano y bloquear futuras re-maximizaciones. Eliminar con
  `rm /dev/shm/.xfce_moving_window`.
