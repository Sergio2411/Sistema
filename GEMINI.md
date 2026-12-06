# Proyecto Sistema

Repositorio de utilidades y demonios de escritorio Linux personalizados para
un entorno dual XFCE X11 / COSMIC Wayland con dos monitores (DP-1 1360×768 +
eDP-1 1366×768).

## Estructura del proyecto

```
Sistema/
├── wayland-single-window/   # Demonio Rust — maximizado automático y salto de ventanas para COSMIC Wayland
├── focus-or-launch/         # Rust — foca o lanza aplicaciones (XFCE X11)
├── open-interactive-term/   # Rust — abre terminales interactivas
├── volume-sound/            # Rust — retroalimentación sonora al cambiar volumen
├── blender_anime_student/   # Assets de Blender (estilo anime)
├── blender_realistic_student/ # Assets de Blender (estilo realista)
├── opencode-gui/            # GUI para OpenCode
└── (otros scripts y PDFs)
```

El proyecto hermano `../xfce-auto-maximize/` contiene el equivalente X11 del
maximizador automático.

## Convenciones

- Los binarios compilados se instalan en `~/.local/bin/`.
- Los `.desktop` de autostart van en `~/.config/autostart/` con `OnlyShowIn=` según el entorno.
- Los servicios persistentes usan systemd user en `~/.config/systemd/user/`.
- El lenguaje principal es **Rust**. Compilar siempre con `cargo build --release`.

## Al diagnosticar problemas

Antes de leer código fuente de cualquier componente, verificar primero:
1. ¿El entorno activo (`$XDG_CURRENT_DESKTOP`) corresponde al componente en cuestión?
2. ¿El proceso está corriendo? (`pgrep -af <nombre>`)
3. ¿El autostart/.service está configurado correctamente?
