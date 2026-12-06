# Proyecto Sistema

Repositorio de utilidades de escritorio Linux (**XFCE X11**), herramientas de automatización, interfaz web para OpenCode y scripts de optimización del sistema.

---

## Arquitectura general

```mermaid
flowchart TB
    Root["Proyecto Sistema"]

    subgraph Desktop["Utilidades de Escritorio (Rust / XFCE X11)"]
        direction LR
        Focus["focus-or-launch<br/>Selector y lanzador"]
        Term["open-interactive-term<br/>Terminal interactiva"]
        Vol["volume-sound<br/>Sonido de volumen (X11 FFI)"]
    end

    subgraph OpenCode["Ecosistema OpenCode"]
        GUI["opencode-gui<br/>Express + WebSocket :3333"]
        Setup["setup-opencode.sh<br/>Copilot, Gemini, Groq, Cerebras, xAI"]
    end

    subgraph System["Sistema y Red"]
        Net["optimize_network.sh<br/>BBR + fq_codel + sysctl + resolved"]
    end

    Root --> Desktop
    Root --> OpenCode
    Root --> System
```

---

## Resumen punto por punto de lo realizado

### 1. Utilidades de escritorio en Rust (XFCE X11)

Los binarios están escritos en **Rust** (edición 2021, optimizados en `release` con `opt-level = 3`, `lto = true`, `strip = true`) e instalados habitualmente en `~/.local/bin/`, gestionados mediante `~/.config/autostart/` o servicios de usuario `systemd`.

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

---

### 2. Interfaz gráfica y configuración de OpenCode

4. **`opencode-gui/` — Interfaz web estilo Antigravity para OpenCode**
   - Servidor backend en **Node.js** (`server.js`) con **Express** y **WebSockets (`ws`)** escuchando por defecto en el puerto `3333`, junto con frontend estático en `public/` (`index.html`, `css/`, `js/`, `assets/`) y script de arranque `start.sh`.
   - Carga credenciales desde `opencode auth export` y variables de entorno (`GOOGLE_GENERATIVE_AI_API_KEY`, `GOOGLE_API_KEY`, `GROQ_API_KEY`, `CEREBRAS_API_KEY`, `XAI_API_KEY`, `OPENROUTER_API_KEY`, `ANTHROPIC_API_KEY`, etc.).

   ![Captura real opencode-gui](docs/media/opencode_gui.png)

5. **`setup-opencode.sh` — Asistente CLI para proveedores LLM gratuitos**
   - Script interactivo en Bash para autenticar en OpenCode v2 los proveedores gratuitos: **GitHub Copilot** (OAuth), **Google Gemini**, **Groq**, **Cerebras** y **xAI (Grok)** (mediante API key).

---

### 3. Optimización de red del sistema

6. **`optimize_network.sh` — Tuning de red Ethernet (CachyOS / Linux)**
   - Carga y persiste el módulo del kernel `tcp_bbr` (`/etc/modules-load.d/bbr.conf`).
   - Configura `/etc/sysctl.d/99-network-performance.conf` con `fq_codel`, `bbr`, `tcp_fastopen = 3`, `tcp_slow_start_after_idle = 0`, `tcp_mtu_probing = 1`, buffers ampliados (`16 MB`) y `tcp_notsent_lowat = 16384`.
   - Ajusta `systemd-resolved` (`/etc/systemd/resolved.conf.d/tuning.conf`) desactivando `LLMNR` y habilitando caché local.
   - Desactiva la gestión de Wi-Fi en `NetworkManager` (`/etc/NetworkManager/conf.d/10-disable-wifi.conf`) para priorizar Ethernet.

   ![Resumen de optimización de red](docs/media/optimize_network.png)

---

### 4. Documentación y skills de agente

7. **`GEMINI.md` y `.agents/skills/linux-desktop-services/SKILL.md`**
   - Documentación de arquitectura del repositorio, convenciones de compilación/instalación y guía de diagnóstico para los servicios de escritorio en XFCE X11.

---

## Estructura del repositorio

```text
Sistema/
├── .agents/skills/linux-desktop-services/   # Skill de diagnóstico y despliegue
├── docs/media/                              # Capturas y animaciones GIF del README
├── focus-or-launch/                         # Utilidad Rust (XFCE X11)
├── open-interactive-term/                   # Lanzador Rust de xfce4-terminal
├── opencode-gui/                            # Backend Express/WS + frontend web
├── volume-sound/                            # Demonio Rust de sonido de volumen (X11 FFI)
├── GEMINI.md                                # Convenciones del proyecto
├── optimize_network.sh                      # Optimización de red Linux/Ethernet
└── setup-opencode.sh                        # Configuración de LLMs gratuitos en OpenCode
```

---

## Compilación de utilidades Rust

Para cualquiera de los proyectos en Rust (`focus-or-launch`, `open-interactive-term`, `volume-sound`):

```bash
cd <componente>
cargo build --release
cp target/release/<componente> ~/.local/bin/
```
