# Proyecto Sistema

Repositorio de utilidades de escritorio Linux (entorno dual **XFCE X11 / COSMIC Wayland**), herramientas de automatización, interfaz web para OpenCode, scripts de optimización del sistema, assets 3D procedurales en Blender y material educativo interactivo.

---

## Arquitectura general

```mermaid
flowchart TB
    Root["Proyecto Sistema"]

    subgraph Desktop["Entorno Dual de Escritorio (Rust)"]
        direction LR
        COSMIC["COSMIC Wayland<br/>wayland-single-window"]
        XFCE["XFCE X11<br/>focus-or-launch"]
        Shared["Utilidades Comunes<br/>open-interactive-term<br/>volume-sound (X11 FFI)"]
    end

    subgraph OpenCode["Ecosistema OpenCode"]
        GUI["opencode-gui<br/>Express + WebSocket :3333"]
        Setup["setup-opencode.sh<br/>Copilot, Gemini, Groq, Cerebras, xAI"]
    end

    subgraph System["Sistema y Red"]
        Net["optimize_network.sh<br/>BBR + fq_codel + sysctl + resolved"]
    end

    subgraph Creative["3D y Material Educativo"]
        Blender["Blender 5.3+<br/>anime_student & realistic_student"]
        Edu["Educación<br/>Typst / PDF / HTML interactivo"]
    end

    Root --> Desktop
    Root --> OpenCode
    Root --> System
    Root --> Creative
```

---

## Resumen punto por punto de lo realizado

### 1. Demonios y utilidades de escritorio en Rust

Los binarios están escritos en **Rust** (edición 2021, optimizados en `release` con `opt-level = 3`, `lto = true`, `strip = true`) e instalados habitualmente en `~/.local/bin/`, gestionados mediante `~/.config/autostart/` o servicios de usuario `systemd`.

1. **`wayland-single-window/` — Demonio para COSMIC Wayland**
   - Implementado con `cosmic-protocols` (`zcosmic_toplevel_info_v1`, `zcosmic_toplevel_manager_v1`), `wayland-client` y `wayland-protocols` (`ext_foreign_toplevel_list_v1`, `ext_workspace_manager_v1`).
   - Maximiza ventanas automáticamente en el entorno COSMIC Wayland.
   - Detecta el arrastre de ventanas desmaximizadas (`DRAG_JUMP_THRESHOLD_PX = 12`) para hacerlas saltar entre los dos monitores (`DP-1` y `eDP-1`) con enfriamiento anti-rebote (`JUMP_COOLDOWN = 500ms`) y re-maximización automática (`UNMAXIMIZED_REMAXIMIZE_DELAY = 150ms`).

2. **`focus-or-launch/` — Selector / lanzador de ventanas para XFCE X11**
   - Consulta las ventanas abiertas mediante `wmctrl -lx` filtrando por `wm_class`.
   - Compara contra la ventana activa actual (`xdotool getactivewindow`): si ya está enfocada la minimiza (`xdotool windowminimize`), si existe en segundo plano la enfoca, y si no existe lanza la aplicación correspondiente.

3. **`open-interactive-term/` — Lanzador de terminal interactiva**
   - Abre `xfce4-terminal` (`--disable-server`, `--geometry=85x20`) con un comando pre-rellenado editable antes de ejecutar (`read -e -i`).
   - Mantiene la terminal abierta al finalizar (`read`) hasta que el usuario presione Enter y trae la ventana al frente con `wmctrl -R`.

4. **`volume-sound/` — Retroalimentación sonora al cambiar volumen**
   - Escucha eventos de cambio de volumen y reproduce el sonido del sistema (`/usr/share/sounds/freedesktop/stereo/audio-volume-change.oga`).
   - Utiliza FFI directo a `libX11` (`XOpenDisplay`, `XQueryPointer`) para comprobar si el botón izquierdo del ratón sigue presionado (`BUTTON1_MASK`) y evitar reproducir el sonido repetidamente mientras se arrastra el deslizador.

---

### 2. Interfaz gráfica y configuración de OpenCode

5. **`opencode-gui/` — Interfaz web estilo Antigravity para OpenCode**
   - Servidor backend en **Node.js** (`server.js`) con **Express** y **WebSockets (`ws`)** escuchando por defecto en el puerto `3333`, junto con frontend estático en `public/` (`index.html`, `css/`, `js/`, `assets/`) y script de arranque `start.sh`.
   - Carga credenciales desde `opencode auth export` y variables de entorno (`GOOGLE_GENERATIVE_AI_API_KEY`, `GOOGLE_API_KEY`, `GROQ_API_KEY`, `CEREBRAS_API_KEY`, `XAI_API_KEY`, `OPENROUTER_API_KEY`, `ANTHROPIC_API_KEY`, etc.).

6. **`setup-opencode.sh` — Asistente CLI para proveedores LLM gratuitos**
   - Script interactivo en Bash para autenticar en OpenCode v2 los proveedores gratuitos: **GitHub Copilot** (OAuth), **Google Gemini**, **Groq**, **Cerebras** y **xAI (Grok)** (mediante API key).

---

### 3. Optimización de red del sistema

7. **`optimize_network.sh` — Tuning de red Ethernet (CachyOS / Linux)**
   - Carga y persiste el módulo del kernel `tcp_bbr` (`/etc/modules-load.d/bbr.conf`).
   - Configura `/etc/sysctl.d/99-network-performance.conf` con `fq_codel`, `bbr`, `tcp_fastopen = 3`, `tcp_slow_start_after_idle = 0`, `tcp_mtu_probing = 1`, buffers ampliados (`16 MB`) y `tcp_notsent_lowat = 16384`.
   - Ajusta `systemd-resolved` (`/etc/systemd/resolved.conf.d/tuning.conf`) desactivando `LLMNR` y habilitando caché local.
   - Desactiva la gestión de Wi-Fi en `NetworkManager` (`/etc/NetworkManager/conf.d/10-disable-wifi.conf`) para priorizar Ethernet.

---

### 4. Modelado 3D procedural en Blender

8. **`blender_anime_student/` — Personaje estudiante estilo anime**
   - Script procedural `create_character.py` para **Blender 5.3+** (`bpy` / `bmesh`) que construye un personaje con uniforme *sailor fuku*, falda plisada, calcetines blancos, mocasines negros, cabello con flequillo y dos trenzas largas, y bolso escolar.
   - Incluye la escena `anime_student.blend` y renders de vista frontal, trasera y primer plano:

| Vista frontal | Vista trasera | Primer plano |
| :---: | :---: | :---: |
| ![Anime Front](blender_anime_student/render_front.png) | ![Anime Back](blender_anime_student/render_back.png) | ![Anime Closeup](blender_anime_student/render_closeup.png) |

9. **`blender_realistic_student/` — Personaje estudiante realista**
   - Script `create_realistic_character.py` para **Blender 5.3+** basado en **MPFB2 (MakeHuman)** (`HumanService`, `TargetService`, `MaterialService`) con pose anatómica, uniforme *sailor fuku* ajustado mediante *shrinkwrap*, cabello con trenzas, mocasines y bolso escolar.
   - Incluye la escena `realistic_student.blend` y sus renders:

| Vista frontal | Primer plano |
| :---: | :---: |
| ![Realistic Front](blender_realistic_student/render_front.png) | ![Realistic Closeup](blender_realistic_student/render_closeup.png) |

---

### 5. Material educativo y fichas matemáticas

10. **Cuadernillo de repaso (`cuadernillo_repaso_rm.typ`, `Cuadernillo_Repaso_RM_Temas21_22.pdf`, `cuadernillo_repaso_rm_a4.html`)**
    - Cuadernillo de Razonamiento Matemático (Nivel Primaria, Temas 21 y 22) maquetado en **Typst** (formato A4) con su exportación en **PDF** y versión **HTML**.

11. **Tarea extra (`tarea_extra_rm.typ`, `Tarea_Extra_RM_Temas21_22.pdf`)**
    - Ficha de trabajo y evaluación extra de Razonamiento Matemático (2 páginas A4) en **Typst** y **PDF**.

12. **Práctica interactiva web (`trinomio_cubo.html`)**
    - Aplicación web autocontenida en HTML/CSS/JS para practicar de forma interactiva el desarrollo del trinomio al cubo.

| Cuadernillo de Repaso (Pág. 1) | Tarea Extra (Pág. 1) |
| :---: | :---: |
| ![Cuadernillo Repaso](docs/previews/cuadernillo_repaso_p1.png) | ![Tarea Extra](docs/previews/tarea_extra_p1.png) |

---

### 6. Documentación y skills de agente

13. **`GEMINI.md` y `.agents/skills/linux-desktop-services/SKILL.md`**
    - Documentación de arquitectura del repositorio, convenciones de compilación/instalación y guía de diagnóstico para los servicios de escritorio en XFCE X11 y COSMIC Wayland.

---

## Estructura del repositorio

```text
Sistema/
├── .agents/skills/linux-desktop-services/   # Skill de diagnóstico y despliegue
├── blender_anime_student/                   # Script, .blend y renders (anime)
├── blender_realistic_student/               # Script MPFB2, .blend y renders (realista)
├── docs/previews/                           # Vistas previas PNG de los PDFs
├── focus-or-launch/                         # Utilidad Rust (XFCE X11)
├── open-interactive-term/                   # Lanzador Rust de xfce4-terminal
├── opencode-gui/                            # Backend Express/WS + frontend web
├── volume-sound/                            # Demonio Rust de sonido de volumen (X11 FFI)
├── wayland-single-window/                   # Demonio Rust para COSMIC Wayland
├── GEMINI.md                                # Convenciones del proyecto
├── optimize_network.sh                      # Optimización de red Linux/Ethernet
├── setup-opencode.sh                        # Configuración de LLMs gratuitos en OpenCode
├── cuadernillo_repaso_rm.typ / .html / .pdf # Cuadernillo Razonamiento Matemático
├── tarea_extra_rm.typ / .pdf                # Ficha de evaluación extra
└── trinomio_cubo.html                       # Práctica interactiva de trinomio al cubo
```

---

## Compilación de utilidades Rust

Para cualquiera de los proyectos en Rust (`wayland-single-window`, `focus-or-launch`, `open-interactive-term`, `volume-sound`):

```bash
cd <componente>
cargo build --release
cp target/release/<componente> ~/.local/bin/
```
