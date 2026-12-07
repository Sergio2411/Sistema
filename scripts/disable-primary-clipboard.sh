#!/bin/bash
# Disable middle-click paste (PRIMARY clipboard) - Windows-like behavior
# Waits for devices to be ready, then disables button 2 on all pointer devices

sleep 2

# Get all slave pointer device IDs and disable button 2 on each
xinput list --short | grep 'slave  pointer' | grep -oP 'id=\K[0-9]+' | while read id; do
    map=$(xinput get-button-map "$id" 2>/dev/null)
    if [ -n "$map" ]; then
        # Replace the second button (2) with 0 to disable it
        new_map=$(echo "$map" | sed 's/^\([0-9]*\) 2 /\1 0 /')
        xinput set-button-map "$id" $new_map 2>/dev/null
    fi
done
