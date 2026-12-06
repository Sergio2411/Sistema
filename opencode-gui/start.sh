#!/bin/bash
# ─── OpenCode GUI - Script de arranque ───
cd "$(dirname "$0")"

if [ ! -d "node_modules" ]; then
  echo "📦 Instalando dependencias..."
  npm install
fi

echo ""
echo "🚀 Iniciando OpenCode GUI..."
echo ""
node server.js
