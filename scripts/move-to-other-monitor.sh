#!/bin/bash
# Mueve la ventana activa de una pantalla a la otra.
# Diseñado para dos monitores: DP-1 (1360x768 en x=0) y eDP-1 (1366x768 en x=1360)
# Usa xrandr para detectar dinámicamente la geometría de los monitores.

# Obtener la ventana activa
WIN=$(xdotool getactivewindow)
if [ -z "$WIN" ]; then
    exit 1
fi

# Obtener la posición actual de la ventana (relativa al escritorio)
eval $(xdotool getwindowgeometry --shell "$WIN")
WIN_X=$X
WIN_Y=$Y
WIN_W=$WIDTH
WIN_H=$HEIGHT

# Parsear los monitores desde xrandr
# Formato esperado: "WxH+X+Y"
readarray -t MONITORS < <(xrandr --listmonitors | grep -oP '\d+/\d+x\d+/\d+\+\d+\+\d+' | sed 's|/[0-9]*||g')

if [ "${#MONITORS[@]}" -lt 2 ]; then
    notify-send "move-to-other-monitor" "Se necesitan al menos 2 monitores"
    exit 1
fi

# Parsear cada monitor: WxH+X+Y
parse_monitor() {
    local mon="$1"
    local w h x y
    w=$(echo "$mon" | sed 's/x.*//')
    h=$(echo "$mon" | sed 's/.*x//;s/+.*//')
    x=$(echo "$mon" | sed 's/.*+\([0-9]*\)+[0-9]*/\1/')
    y=$(echo "$mon" | sed 's/.*+//')
    echo "$w $h $x $y"
}

read M0_W M0_H M0_X M0_Y <<< $(parse_monitor "${MONITORS[0]}")
read M1_W M1_H M1_X M1_Y <<< $(parse_monitor "${MONITORS[1]}")

# Determinar en cuál monitor está la ventana
WIN_CENTER_X=$((WIN_X + WIN_W / 2))

in_monitor() {
    local mx=$1 mw=$2
    if [ "$WIN_CENTER_X" -ge "$mx" ] && [ "$WIN_CENTER_X" -lt "$((mx + mw))" ]; then
        return 0
    fi
    return 1
}

if in_monitor "$M0_X" "$M0_W"; then
    # Está en monitor 0 → mover a monitor 1
    SRC_X=$M0_X; SRC_W=$M0_W; SRC_H=$M0_H; SRC_Y=$M0_Y
    DST_X=$M1_X; DST_W=$M1_W; DST_H=$M1_H; DST_Y=$M1_Y
else
    # Está en monitor 1 → mover a monitor 0
    SRC_X=$M1_X; SRC_W=$M1_W; SRC_H=$M1_H; SRC_Y=$M1_Y
    DST_X=$M0_X; DST_W=$M0_W; DST_H=$M0_H; DST_Y=$M0_Y
fi

# Detectar si la ventana está en pantalla completa o maximizada
STATE=$(xprop -id "$WIN" _NET_WM_STATE 2>/dev/null)
IS_FULLSCREEN=0
IS_MAXIMIZED=0

if echo "$STATE" | grep -q "_NET_WM_STATE_FULLSCREEN"; then
    IS_FULLSCREEN=1
fi
if echo "$STATE" | grep -q "_NET_WM_STATE_MAXIMIZED_HORZ" || echo "$STATE" | grep -q "_NET_WM_STATE_MAXIMIZED_VERT"; then
    IS_MAXIMIZED=1
fi

# Evitar conflicto con el demonio de auto-maximizado durante el traslado
touch /dev/shm/.xfce_moving_window
trap 'rm -f /dev/shm/.xfce_moving_window' EXIT

# Desactivar temporalmente pantalla completa y/o maximización para que xfwm4 permita moverla
if [ "$IS_FULLSCREEN" -eq 1 ]; then
    wmctrl -i -r "$WIN" -b remove,fullscreen
fi
if [ "$IS_MAXIMIZED" -eq 1 ] || [ "$IS_FULLSCREEN" -eq 1 ]; then
    wmctrl -i -r "$WIN" -b remove,maximized_vert,maximized_horz
fi

# Breve pausa para que xfwm4 actualice las restricciones de la ventana
sleep 0.05

if [ "$IS_FULLSCREEN" -eq 1 ] || [ "$IS_MAXIMIZED" -eq 1 ]; then
    # Posicionar dentro del monitor destino para luego restaurar el estado completo
    NEW_X=$((DST_X + 50))
    NEW_Y=$((DST_Y + 50))
else
    # Calcular la posición relativa dentro del monitor fuente
    REL_X=$((WIN_X - SRC_X))
    REL_Y=$((WIN_Y - SRC_Y))

    # Escalar la posición proporcionalmente al monitor destino
    if [ "$SRC_W" -ne 0 ]; then
        NEW_X=$(( DST_X + REL_X * DST_W / SRC_W ))
    else
        NEW_X=$DST_X
    fi
    NEW_Y=$(( DST_Y + REL_Y ))

    # Asegurar que la ventana no se salga del monitor destino
    if [ "$((NEW_X + WIN_W))" -gt "$((DST_X + DST_W))" ]; then
        NEW_X=$((DST_X + DST_W - WIN_W))
    fi
    if [ "$NEW_X" -lt "$DST_X" ]; then
        NEW_X=$DST_X
    fi
fi

# Mover la ventana
xdotool windowmove "$WIN" "$NEW_X" "$NEW_Y"
sleep 0.05

# Eliminar el archivo de traslado antes de re-maximizar para sincronizar con el demonio
rm -f /dev/shm/.xfce_moving_window

# Restaurar estado de pantalla completa o maximizado en el nuevo monitor
if [ "$IS_FULLSCREEN" -eq 1 ]; then
    wmctrl -i -r "$WIN" -b add,fullscreen
elif [ "$IS_MAXIMIZED" -eq 1 ]; then
    wmctrl -i -r "$WIN" -b add,maximized_vert,maximized_horz
fi

# Activar la ventana en la nueva posición
xdotool windowactivate "$WIN"
