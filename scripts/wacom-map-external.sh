#!/bin/bash
# =============================================================================
# wacom-map-external.sh - Mapear tableta Wacom a pantalla externa
# =============================================================================
export DISPLAY="${DISPLAY:-:0}"
export XAUTHORITY="${XAUTHORITY:-$HOME/.Xauthority}"

OUTPUT="${1}"

# Si no se pasó pantalla por argumento, auto-detectar
if [ -z "$OUTPUT" ]; then
    # Prioridad: DP-1 si está conectado
    if xrandr --query 2>/dev/null | grep -q "^DP-1 connected"; then
        OUTPUT="DP-1"
    else
        # Primer monitor externo conectado (no eDP ni LVDS)
        OUTPUT=$(xrandr --query 2>/dev/null | grep " connected" | grep -vE "^(eDP|LVDS)" | head -n1 | cut -d' ' -f1)
    fi
fi

if [ -z "$OUTPUT" ]; then
    OUTPUT="DP-1"
fi

# Verificar que la pantalla externa esté conectada
if ! xrandr --query 2>/dev/null | grep -q "^${OUTPUT} connected"; then
    echo "⚠ La pantalla '$OUTPUT' no está conectada."
    exit 1
fi

MAPPED=0

# Mapear todos los dispositivos apuntadores Wacom (stylus, eraser, etc.) por ID
while IFS= read -r DEV_ID; do
    if [ -n "$DEV_ID" ]; then
        if xinput map-to-output "$DEV_ID" "$OUTPUT" 2>/dev/null; then
            DEV_NAME=$(xinput list --name-only "$DEV_ID" 2>/dev/null)
            echo "✓ Mapeado: '$DEV_NAME' (id $DEV_ID) → $OUTPUT"
            MAPPED=1
        fi
    fi
done < <(xinput list 2>/dev/null | grep -iE "slave\s+pointer.*(wacom|huion|xp-pen|pen )" | grep -o 'id=[0-9]*' | cut -d= -f2)

if [ $MAPPED -eq 1 ]; then
    echo "✓ Tableta gráfica mapeada con éxito a $OUTPUT."
else
    echo "✗ No se encontraron dispositivos de tableta para mapear."
    exit 1
fi
