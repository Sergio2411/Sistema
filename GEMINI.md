# Proyecto Sistema

Repositorio de utilidades y demonios de escritorio Linux personalizados para
XFCE X11 con dos monitores (DP-1 1360×768 + eDP-1 1366×768).

## Estructura del proyecto

```
Sistema/
├── bing-wallpaper/          # Rust — fondo diario de Bing
├── focus-or-launch/         # Rust — foca o lanza aplicaciones (XFCE X11)
├── open-interactive-term/   # Rust — abre terminales interactivas
├── scripts/                 # Scripts Bash auxiliares (red, Wacom, portapapeles)
├── system-config/           # Respaldo de configs OS, kernel, X11, systemd y XFCE
├── toggle-backlight/        # C — alterna LED Scroll Lock / backlight (XKB)
├── volume-sound/            # Rust — retroalimentación sonora al cambiar volumen
├── wacom-watcher/           # Rust — auto-mapeo USB de tableta Wacom a DP-1
└── xfce-auto-maximize/      # Rust — auto-maximizado XFCE y move-to-other-monitor
```

## Convenciones

- Los binarios compilados se instalan en `~/.local/bin/`.
- Los `.desktop` de autostart van en `~/.config/autostart/` con `OnlyShowIn=XFCE;`.
- Los servicios persistentes usan systemd user en `~/.config/systemd/user/`.
- El lenguaje principal es **Rust**. Compilar siempre con `cargo build --release`.

## Al diagnosticar problemas

Antes de leer código fuente de cualquier componente, verificar primero:
1. ¿El entorno activo (`$XDG_CURRENT_DESKTOP`) corresponde al componente en cuestión?
2. ¿El proceso está corriendo? (`pgrep -af <nombre>`)
3. ¿El autostart/.service está configurado correctamente?
