# Proyecto Sistema

Repositorio de utilidades de escritorio Linux (**XFCE X11**), herramientas de automatización, interfaz web para OpenCode, scripts de optimización del sistema y material educativo interactivo.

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

    subgraph Edu["Material Educativo"]
        Typst["Cuadernillo y Tarea Extra<br/>Typst / PDF / HTML"]
        Interactive["trinomio_cubo.html<br/>Práctica interactiva"]
    end

    Root --> Desktop
    Root --> OpenCode
    Root --> System
    Root --> Edu
```

---

## Resumen punto por punto de lo realizado

### 1. Utilidades de escritorio en Rust (XFCE X11)

Los binarios están escritos en **Rust** (edición 2021, optimizados en `release` con `opt-level = 3`, `lto = true`, `strip = true`) e instalados habitualmente en `~/.local/bin/`, gestionados mediante `~/.config/autostart/` o servicios de usuario `systemd`.

1. **`focus-or-launch/` — Selector / lanzador de ventanas para XFCE X11**
   - Consulta las ventanas abiertas mediante `wmctrl -lx` filtrando por `wm_class`.
   - Compara contra la ventana activa actual (`xdotool getactivewindow`): si ya está enfocada la minimiza (`xdotool windowminimize`), si existe en segundo plano la enfoca, y si no existe lanza la aplicación correspondiente.

2. **`open-interactive-term/` — Lanzador de terminal interactiva**
   - Abre `xfce4-terminal` (`--disable-server`, `--geometry=85x20`) con un comando pre-rellenado editable antes de ejecutar (`read -e -i`).
   - Mantiene la terminal abierta al finalizar (`read`) hasta que el usuario presione Enter y trae la ventana al frente con `wmctrl -R`.

3. **`volume-sound/` — Retroalimentación sonora al cambiar volumen**
   - Escucha eventos de cambio de volumen y reproduce el sonido del sistema (`/usr/share/sounds/freedesktop/stereo/audio-volume-change.oga`).
   - Utiliza FFI directo a `libX11` (`XOpenDisplay`, `XQueryPointer`) para comprobar si el botón izquierdo del ratón sigue presionado (`BUTTON1_MASK`) y evitar reproducir el sonido repetidamente mientras se arrastra el deslizador.

---

### 2. Interfaz gráfica y configuración de OpenCode

4. **`opencode-gui/` — Interfaz web estilo Antigravity para OpenCode**
   - Servidor backend en **Node.js** (`server.js`) con **Express** y **WebSockets (`ws`)** escuchando por defecto en el puerto `3333`, junto con frontend estático en `public/` (`index.html`, `css/`, `js/`, `assets/`) y script de arranque `start.sh`.
   - Carga credenciales desde `opencode auth export` y variables de entorno (`GOOGLE_GENERATIVE_AI_API_KEY`, `GOOGLE_API_KEY`, `GROQ_API_KEY`, `CEREBRAS_API_KEY`, `XAI_API_KEY`, `OPENROUTER_API_KEY`, `ANTHROPIC_API_KEY`, etc.).

5. **`setup-opencode.sh` — Asistente CLI para proveedores LLM gratuitos**
   - Script interactivo en Bash para autenticar en OpenCode v2 los proveedores gratuitos: **GitHub Copilot** (OAuth), **Google Gemini**, **Groq**, **Cerebras** y **xAI (Grok)** (mediante API key).

---

### 3. Optimización de red del sistema

6. **`optimize_network.sh` — Tuning de red Ethernet (CachyOS / Linux)**
   - Carga y persiste el módulo del kernel `tcp_bbr` (`/etc/modules-load.d/bbr.conf`).
   - Configura `/etc/sysctl.d/99-network-performance.conf` con `fq_codel`, `bbr`, `tcp_fastopen = 3`, `tcp_slow_start_after_idle = 0`, `tcp_mtu_probing = 1`, buffers ampliados (`16 MB`) y `tcp_notsent_lowat = 16384`.
   - Ajusta `systemd-resolved` (`/etc/systemd/resolved.conf.d/tuning.conf`) desactivando `LLMNR` y habilitando caché local.
   - Desactiva la gestión de Wi-Fi en `NetworkManager` (`/etc/NetworkManager/conf.d/10-disable-wifi.conf`) para priorizar Ethernet.

---

### 4. Material educativo y fichas matemáticas

7. **Cuadernillo de repaso (`cuadernillo_repaso_rm.typ`, `Cuadernillo_Repaso_RM_Temas21_22.pdf`, `cuadernillo_repaso_rm_a4.html`)**
   - Cuadernillo de Razonamiento Matemático (Nivel Primaria, Temas 21 y 22) maquetado en **Typst** (formato A4) con su exportación en **PDF** y versión **HTML**.

8. **Tarea extra (`tarea_extra_rm.typ`, `Tarea_Extra_RM_Temas21_22.pdf`)**
   - Ficha de trabajo y evaluación extra de Razonamiento Matemático (2 páginas A4) en **Typst** y **PDF**.

9. **Práctica interactiva web (`trinomio_cubo.html`)**
   - Aplicación web autocontenida en HTML/CSS/JS para practicar de forma interactiva el desarrollo del trinomio al cubo.

| Cuadernillo de Repaso (Pág. 1) | Tarea Extra (Pág. 1) |
| :---: | :---: |
| ![Cuadernillo Repaso](docs/previews/cuadernillo_repaso_p1.png) | ![Tarea Extra](docs/previews/tarea_extra_p1.png) |

---

### 5. Documentación y skills de agente

10. **`GEMINI.md` y `.agents/skills/linux-desktop-services/SKILL.md`**
    - Documentación de arquitectura del repositorio, convenciones de compilación/instalación y guía de diagnóstico para los servicios de escritorio en XFCE X11.

---

## Estructura del repositorio

```text
Sistema/
├── .agents/skills/linux-desktop-services/   # Skill de diagnóstico y despliegue
├── docs/previews/                           # Vistas previas PNG de los PDFs
├── focus-or-launch/                         # Utilidad Rust (XFCE X11)
├── open-interactive-term/                   # Lanzador Rust de xfce4-terminal
├── opencode-gui/                            # Backend Express/WS + frontend web
├── volume-sound/                            # Demonio Rust de sonido de volumen (X11 FFI)
├── GEMINI.md                                # Convenciones del proyecto
├── optimize_network.sh                      # Optimización de red Linux/Ethernet
├── setup-opencode.sh                        # Configuración de LLMs gratuitos en OpenCode
├── cuadernillo_repaso_rm.typ / .html / .pdf # Cuadernillo Razonamiento Matemático
├── tarea_extra_rm.typ / .pdf                # Ficha de evaluación extra
└── trinomio_cubo.html                       # Práctica interactiva de trinomio al cubo
```

---

## Compilación de utilidades Rust

Para cualquiera de los proyectos en Rust (`focus-or-launch`, `open-interactive-term`, `volume-sound`):

```bash
cd <componente>
cargo build --release
cp target/release/<componente> ~/.local/bin/
```
