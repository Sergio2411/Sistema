#!/bin/bash
# ============================================================
# Script de configuración de OpenCode - Proveedores LLM Gratuitos
# ============================================================
# Este script te guía para conectar todos los LLMs gratuitos
# disponibles en OpenCode v2.
#
# Proveedores gratuitos soportados:
#   1. GitHub Copilot  - Gratuito con cuenta GitHub (OAuth)
#   2. Google Gemini   - API key gratuita (aistudio.google.com)
#   3. Groq            - API key gratuita (console.groq.com)
#   4. Cerebras        - API key gratuita (cloud.cerebras.ai)
#   5. xAI (Grok)      - API key gratuita (console.x.ai)
# ============================================================

set -e

GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
RED='\033[0;31m'
NC='\033[0m' # No Color
BOLD='\033[1m'

echo -e "${BOLD}${BLUE}"
echo "╔══════════════════════════════════════════════════════╗"
echo "║     OpenCode - Configuración de LLMs Gratuitos      ║"
echo "╚══════════════════════════════════════════════════════╝"
echo -e "${NC}"

# Verificar que opencode está instalado
if ! command -v opencode &> /dev/null; then
    echo -e "${RED}Error: opencode no está instalado.${NC}"
    echo "Instálalo con: npm install -g @opencode/cli"
    exit 1
fi

echo -e "${GREEN}✓ OpenCode $(opencode --version) detectado${NC}"
echo ""

# ─── 1. GitHub Copilot (OAuth - No necesita API key) ───
echo -e "${BOLD}${YELLOW}[1/5] GitHub Copilot${NC} (Gratuito con cuenta GitHub)"
echo -e "      Necesitas una cuenta de GitHub con Copilot Free habilitado."
echo -e "      Se abrirá un flujo OAuth en tu navegador."
read -p "      ¿Conectar GitHub Copilot? (s/n): " copilot_choice
if [[ "$copilot_choice" == "s" || "$copilot_choice" == "S" ]]; then
    echo -e "      ${BLUE}Ejecutando: opencode auth login github-copilot${NC}"
    opencode auth login github-copilot || echo -e "      ${RED}Error al conectar Copilot. Puedes intentar manualmente después.${NC}"
fi
echo ""

# ─── 2. Google Gemini (API Key) ───
echo -e "${BOLD}${YELLOW}[2/5] Google Gemini${NC} (API key gratuita)"
echo -e "      Obtén tu clave en: ${BLUE}https://aistudio.google.com/apikey${NC}"
read -p "      ¿Conectar Google Gemini? (s/n): " google_choice
if [[ "$google_choice" == "s" || "$google_choice" == "S" ]]; then
    echo -e "      ${BLUE}Ejecutando: opencode auth login google${NC}"
    opencode auth login google --method key || echo -e "      ${RED}Error al conectar Google. Puedes intentar manualmente después.${NC}"
fi
echo ""

# ─── 3. Groq (API Key) ───
echo -e "${BOLD}${YELLOW}[3/5] Groq${NC} (API key gratuita - inferencia ultrarrápida)"
echo -e "      Obtén tu clave en: ${BLUE}https://console.groq.com/keys${NC}"
read -p "      ¿Conectar Groq? (s/n): " groq_choice
if [[ "$groq_choice" == "s" || "$groq_choice" == "S" ]]; then
    echo -e "      ${BLUE}Ejecutando: opencode auth login groq${NC}"
    opencode auth login groq --method key || echo -e "      ${RED}Error al conectar Groq. Puedes intentar manualmente después.${NC}"
fi
echo ""

# ─── 4. Cerebras (API Key) ───
echo -e "${BOLD}${YELLOW}[4/5] Cerebras${NC} (API key gratuita - inferencia rápida)"
echo -e "      Obtén tu clave en: ${BLUE}https://cloud.cerebras.ai/platform${NC}"
read -p "      ¿Conectar Cerebras? (s/n): " cerebras_choice
if [[ "$cerebras_choice" == "s" || "$cerebras_choice" == "S" ]]; then
    echo -e "      ${BLUE}Ejecutando: opencode auth login cerebras${NC}"
    opencode auth login cerebras --method key || echo -e "      ${RED}Error al conectar Cerebras. Puedes intentar manualmente después.${NC}"
fi
echo ""

# ─── 5. xAI / Grok (API Key) ───
echo -e "${BOLD}${YELLOW}[5/5] xAI (Grok)${NC} (API key gratuita)"
echo -e "      Obtén tu clave en: ${BLUE}https://console.x.ai${NC}"
read -p "      ¿Conectar xAI? (s/n): " xai_choice
if [[ "$xai_choice" == "s" || "$xai_choice" == "S" ]]; then
    echo -e "      ${BLUE}Ejecutando: opencode auth login xai${NC}"
    opencode auth login xai --method key || echo -e "      ${RED}Error al conectar xAI. Puedes intentar manualmente después.${NC}"
fi
echo ""

# ─── Resumen ───
echo -e "${BOLD}${GREEN}"
echo "╔══════════════════════════════════════════════════════╗"
echo "║              Configuración Completada                ║"
echo "╚══════════════════════════════════════════════════════╝"
echo -e "${NC}"
echo -e "Proveedores conectados:"
opencode auth list 2>&1
echo ""
echo -e "${BOLD}Para usar OpenCode:${NC}"
echo -e "  1. cd a tu proyecto"
echo -e "  2. Ejecuta: ${GREEN}opencode${NC}"
echo -e "  3. Dentro, usa ${YELLOW}/models${NC} para cambiar de modelo"
echo -e "  4. Usa ${YELLOW}/connect${NC} para agregar más proveedores"
echo ""
echo -e "${BLUE}¡Listo para programar con IA! 🚀${NC}"
