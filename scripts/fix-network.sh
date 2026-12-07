#!/bin/bash
# =============================================================
# Script de corrección de red para CachyOS
# 1. Corrige DNS degradado (EDNS0 bloqueado por router/ISP)
# 2. Activa IPv6 Privacy Extensions (oculta tu IP real)
# =============================================================

echo "════════════════════════════════════════════════════════"
echo "  Corrección de Red - CachyOS"
echo "════════════════════════════════════════════════════════"
echo ""

# --- 1. Corregir DNS degradado (desactivar EDNS0) ---
echo "[1/3] Corrigiendo DNS degradado (EDNS0)..."

sudo tee /etc/systemd/resolved.conf.d/fix-edns0.conf > /dev/null << 'EOF'
[Resolve]
# Desactivar EDNS0 porque el router/ISP lo bloquea,
# causando degradación UDP+EDNS0 → UDP → TCP en cada consulta DNS.
EDNSPacketSize=0
EOF

echo "  ✓ Archivo /etc/systemd/resolved.conf.d/fix-edns0.conf creado"

# --- 2. Activar IPv6 Privacy Extensions ---
echo ""
echo "[2/3] Activando IPv6 Privacy Extensions..."

# Configurar sysctl permanente
sudo tee /etc/sysctl.d/60-ipv6-privacy.conf > /dev/null << 'EOF'
# IPv6 Privacy Extensions (RFC 4941)
# Genera direcciones IPv6 temporales y aleatorias en lugar de exponer
# la dirección permanente derivada de la MAC del equipo.
# 2 = usar direcciones temporales por defecto y preferirlas
net.ipv6.conf.all.use_tempaddr = 2
net.ipv6.conf.default.use_tempaddr = 2
net.ipv6.conf.enp2s0.use_tempaddr = 2
EOF

# Aplicar inmediatamente
sudo sysctl -p /etc/sysctl.d/60-ipv6-privacy.conf

echo "  ✓ IPv6 Privacy Extensions activadas"

# --- 3. Reiniciar servicios afectados ---
echo ""
echo "[3/3] Reiniciando servicios..."

sudo systemctl restart systemd-resolved
echo "  ✓ systemd-resolved reiniciado"

# Renovar la conexión de red para obtener nuevas IPs temporales
sudo nmcli connection down "Conexión cableada 1" 2>/dev/null
sleep 1
sudo nmcli connection up "Conexión cableada 1" 2>/dev/null
echo "  ✓ Conexión de red renovada"

echo ""
echo "════════════════════════════════════════════════════════"
echo "  ✅ Correcciones aplicadas exitosamente"
echo ""
echo "  • DNS: Ya no intentará EDNS0 (evita degradación)"
echo "  • IPv6: Ahora usa direcciones temporales aleatorias"
echo "════════════════════════════════════════════════════════"
echo ""
echo "Presiona ENTER para cerrar esta ventana..."
read
