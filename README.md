# Proyecto Sistema

Repositorio integral de utilidades de escritorio (**XFCE X11**), demonios en Rust/C, scripts de sistema y registro completo de las modificaciones aplicadas sobre la instalación de fábrica de **CachyOS / Linux** (kernel, red, X11, udev, systemd user y configuración de XFCE).

---

## Arquitectura general

```mermaid
flowchart TB
    Root["Proyecto Sistema"]

    subgraph Desktop["Utilidades de Escritorio (Rust / C — XFCE X11)"]
        direction LR
        Focus["focus-or-launch<br/>Selector y lanzador"]
        Term["open-interactive-term<br/>Terminal interactiva"]
        Vol["volume-sound<br/>Sonido de volumen (X11 FFI)"]
        AutoMax["xfce-auto-maximize<br/>+ move-to-other-monitor"]
        Bing["bing-wallpaper<br/>Fondo diario de Bing"]
        Wacom["wacom-watcher<br/>Auto-mapeo Wacom a DP-1"]
        Backlight["toggle-backlight<br/>LED Scroll Lock (XKB)"]
    end

    subgraph System["Scripts de Sistema, Red y CLI"]
        Net["optimize_network.sh / fix-network.sh<br/>BBR + fq_codel + sysctl + resolved"]
        Scripts["scripts/<br/>disable-primary-clipboard, wacom-*"]
        Setup["setup-opencode.sh<br/>Copilot, Gemini, Groq, Cerebras, xAI"]
    end

    subgraph Config["system-config/ (Cambios sobre XFCE y OS de fábrica)"]
        Etc["etc/<br/>sysctl.d, modules-load.d, udev, X11, resolved"]
        UserUnits["systemd-user/ y autostart/<br/>Servicios y .desktop"]
        Xfconf["xfce4-xfconf/<br/>Pantalla, energía, atajos, monitores"]
    end

    Root --> Desktop
    Root --> System
    Root --> Config
```

---

## Resumen punto por punto de lo realizado

### 1. Utilidades y demonios de escritorio (XFCE X11)

Los binarios en **Rust** (edición 2021) se compilan con `cargo build --release` y se instalan en `~/.local/bin/`, gestionados mediante `~/.config/autostart/` o servicios de usuario `systemd`.

1. **`focus-or-launch/` — Selector / lanzador de ventanas para XFCE X11**
   - Consulta las ventanas abiertas mediante `wmctrl -lx` filtrando por `wm_class`.
   - Compara contra la ventana activa actual (`xdotool getactivewindow`): si ya está enfocada la minimiza (`xdotool windowminimize`), si existe en segundo plano la enfoca, y si no existe lanza la aplicación correspondiente.

   ![Demostración focus-or-launch](docs/media/focus_or_launch.gif)

2. **`open-interactive-term/` — Lanzador de terminal interactiva**
   - Abre `xfce4-terminal` (`--disable-server`, `--geometry=85x20`) con un comando pre-rellenado editable antes de ejecutar (`read -e -i`).
   - Mantiene la terminal abierta al finalizar (`read`) hasta que el usuario presione Enter y trae la ventana al frente con `wmctrl -R`.

   ![Captura real open-interactive-term](docs/media/open_interactive_term.png)

3. **`volume-sound/` — Retroalimentación sonora al cambiar volumen**
   - Escucha eventos de cambio de volumen y reproduce el sonido del sistema (`/usr/share/sounds/freedesktop/stereo/audio-volume-change.oga`).
   - Utiliza FFI directo a `libX11` (`XOpenDisplay`, `XQueryPointer`) para comprobar si el botón izquierdo del ratón sigue presionado (`BUTTON1_MASK`) y evitar reproducir el sonido repetidamente mientras se arrastra el deslizador.

   ![Demostración volume-sound](docs/media/volume_sound.gif)

4. **`xfce-auto-maximize/` — Auto-maximizado y salto entre monitores (`x11rb`)**
   - Incluye dos binarios en Rust: `xfce-auto-maximize` (maximiza ventanas automáticamente y permite moverlas entre monitores al arrastrar en XFCE X11) y `move-to-other-monitor` (mueve la ventana activa entre `DP-1` y `eDP-1`).

5. **`bing-wallpaper/` — Fondo de pantalla diario de Bing**
   - Descarga la imagen diaria de Bing (`ureq`, `serde_json`) y la aplica en XFCE, ejecutado por `bing-wallpaper.timer` (06:00 AM) y al iniciar sesión (`bing-wallpaper.desktop`).

6. **`wacom-watcher/` — Demonio de mapeo automático Wacom**
   - Escucha eventos `udev` y usa `x11rb` (`randr`) para mapear la tableta Wacom al monitor externo `DP-1` al conectar por USB (`wacom-watcher.service` y `wacom-map-external.desktop`).

7. **`toggle-backlight/` — Control de retroiluminación del teclado (`toggle-backlight.c`)**
   - Utilidad ligera en C (`libX11` / `XKBlib`) que alterna el indicador `Scroll Lock` para encender o apagar la luz del teclado mediante la tecla `Scroll_Lock`.

---

### 2. Scripts de sistema, red y CLI

8. **`optimize_network.sh` y `scripts/fix-network.sh` — Tuning de red Ethernet (CachyOS / Linux)**
   - Carga y persiste el módulo del kernel `tcp_bbr` (`/etc/modules-load.d/bbr.conf`).
   - Configura `/etc/sysctl.d/99-network-performance.conf` (`fq_codel`, `bbr`, `tcp_fastopen = 3`, `tcp_slow_start_after_idle = 0`, `tcp_mtu_probing = 1`, buffers de `16 MB` y `tcp_notsent_lowat = 16384`) y `/etc/sysctl.d/60-ipv6-privacy.conf` (RFC 4941, `use_tempaddr = 2`).
   - Ajusta `systemd-resolved` (`EDNSPacketSize=0`, `DNSOverTLS=opportunistic`, `LLMNR=no`, caché local) y desactiva Wi-Fi en `NetworkManager` (`10-disable-wifi.conf`).

   ![Resumen de optimización de red](docs/media/optimize_network.png)

9. **`scripts/` — Utilidades auxiliares de escritorio**
   - `disable-primary-clipboard.sh`: deshabilita el pegado con clic central (botón 2 en `xinput`) para comportamiento estilo Windows.
   - `wacom-hotplug-watcher.sh` y `wacom-map-external.sh`: wrapper de inicio y script manual de mapeo Wacom a `DP-1`.
   - `move-to-other-monitor.sh`: versión Bash previa de respaldo del salto de ventanas entre monitores.

10. **`setup-opencode.sh` — Asistente CLI para proveedores LLM gratuitos**
    - Script interactivo en Bash para autenticar en OpenCode v2: **GitHub Copilot**, **Google Gemini**, **Groq**, **Cerebras** y **xAI (Grok)**.

---

### 3. Cambios registrados sobre XFCE y el sistema operativo (`system-config/`)

- **Energía y pantalla (sin apagado durante al menos 45 min)**:
  - `xfce4-screensaver.xml`: `/saver/enabled = false`, `/saver/idle-activation/enabled = false`, `/saver/idle-activation/delay = 45` min (`XGetScreenSaver` en `2700s`), `/lock/enabled = false`.
  - `xfce4-power-manager.xml`: `dpms-enabled = false`, `inactivity-on-ac = 0`, `brightness-on-ac = 2700` (`45` min), `brightness-on-battery = 2700` (`45` min), `profile-on-ac/battery = performance`.
- **Kernel, red y hardware (`/etc/`)**:
  - `etc/modules-load.d/bbr.conf`, `etc/sysctl.d/60-ipv6-privacy.conf`, `etc/sysctl.d/99-network-performance.conf`.
  - `etc/NetworkManager/conf.d/10-disable-wifi.conf`, `etc/systemd/resolved.conf.d/*.conf`.
  - `etc/udev/rules.d/90-wacom-powersave.rules`: deshabilita autosuspensión USB para Wacom (`056a`) y hub Genesys Logic (`05e3:0608`).
  - `etc/X11/xorg.conf.d/00-keyboard.conf` (layout `es`, `pc105`) y `99-wacom-map.conf` (`MapToOutput DP-1`).
- **Sesión XFCE y servicios (`systemd-user/`, `autostart/`, `xfce4-xfconf/`)**:
  - Unidades `bing-wallpaper.{service,timer}`, `volume-sound.service`, `wacom-watcher.service`.
  - Entradas `.desktop` en `~/.config/autostart/` y XML de `xfconf` (`xfce4-keyboard-shortcuts.xml`, `xfwm4.xml`, `displays.xml`, `xfce4-panel.xml`, `xfce4-session.xml`, `xsettings.xml`).

---

## Estructura del repositorio

```text
Sistema/
├── .agents/skills/linux-desktop-services/   # Skill de diagnóstico y despliegue
├── bing-wallpaper/                          # Demonio Rust de fondo diario de Bing
├── docs/media/                              # Capturas y animaciones GIF del README
├── focus-or-launch/                         # Utilidad Rust (XFCE X11)
├── open-interactive-term/                   # Lanzador Rust de xfce4-terminal
├── scripts/                                 # Scripts auxiliares de escritorio y red
├── system-config/                           # Registro de cambios OS, kernel, X11 y XFCE
│   ├── autostart/
│   ├── etc/
│   ├── systemd-user/
│   └── xfce4-xfconf/
├── toggle-backlight/                        # Utilidad C para Scroll Lock / luz teclado
├── volume-sound/                            # Demonio Rust de sonido de volumen (X11 FFI)
├── wacom-watcher/                           # Demonio Rust de auto-mapeo Wacom
├── xfce-auto-maximize/                      # Auto-maximizado + move-to-other-monitor (Rust)
├── GEMINI.md                                # Convenciones del proyecto
├── optimize_network.sh                      # Optimización de red Linux/Ethernet
└── setup-opencode.sh                        # Configuración de LLMs gratuitos en OpenCode
```

---

## Compilación de utilidades

Para cualquiera de los proyectos en Rust (`focus-or-launch`, `open-interactive-term`, `volume-sound`, `xfce-auto-maximize`, `bing-wallpaper`, `wacom-watcher`):

```bash
cd <componente>
cargo build --release
cp target/release/<binario> ~/.local/bin/
```

Para `toggle-backlight`:

```bash
gcc -O2 toggle-backlight/toggle-backlight.c -o ~/.local/bin/toggle-backlight -lX11
```
