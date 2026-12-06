#!/usr/bin/env bash
# Script de optimización de red para Ethernet (CachyOS / Linux)
# Requiere permisos de root (sudo)

set -euo pipefail

echo "==> 1. Configurando carga del módulo tcp_bbr..."
modprobe tcp_bbr || true
cat << 'EOF' > /etc/modules-load.d/bbr.conf
tcp_bbr
EOF

echo "==> 2. Aplicando parámetros sysctl de red de alto rendimiento..."
cat << 'EOF' > /etc/sysctl.d/99-network-performance.conf
# Optimización de congestión TCP
net.core.default_qdisc = fq_codel
net.ipv4.tcp_congestion_control = bbr

# TCP Fast Open (Cliente y Servidor)
net.ipv4.tcp_fastopen = 3

# Evitar que TCP reinicie ventana tras inactividad (mejor respuesta en navegación/juegos/SSH)
net.ipv4.tcp_slow_start_after_idle = 0

# Descubrimiento de MTU Path (evita agujeros negros de paquetes MTU)
net.ipv4.tcp_mtu_probing = 1

# Optimización de buffers para conexiones de alta velocidad (hasta 1Gbps+)
net.core.rmem_max = 16777216
net.core.wmem_max = 16777216
net.core.rmem_default = 1048576
net.core.wmem_default = 1048576
net.core.optmem_max = 65536
net.ipv4.tcp_rmem = 4096 1048576 16777216
net.ipv4.tcp_wmem = 4096 1048576 16777216

# Mitigar bufferbloat en cola de socket local
net.ipv4.tcp_notsent_lowat = 16384

# Reutilización y reciclaje rápido de conexiones cerradas
net.ipv4.tcp_tw_reuse = 1
net.ipv4.tcp_fin_timeout = 15

# Colas del sistema
net.core.netdev_max_backlog = 16384
net.core.somaxconn = 8192
net.ipv4.tcp_max_syn_backlog = 4096
EOF

sysctl --system

echo "==> 3. Optimizando systemd-resolved (desactivar LLMNR innecesario)..."
mkdir -p /etc/systemd/resolved.conf.d
cat << 'EOF' > /etc/systemd/resolved.conf.d/tuning.conf
[Resolve]
LLMNR=no
DNSSEC=allow-downgrade
Cache=yes
CacheFromLocalhost=yes
EOF

systemctl restart systemd-resolved

echo "==> 4. Asegurando desactivación total y permanente de Wi-Fi en NetworkManager..."
mkdir -p /etc/NetworkManager/conf.d
cat << 'EOF' > /etc/NetworkManager/conf.d/10-disable-wifi.conf
[device-wifi]
match-device=type:wifi
managed=0
EOF

echo "==> ¡Optimizaciones aplicadas exitosamente y configuradas para persistir siempre!"
