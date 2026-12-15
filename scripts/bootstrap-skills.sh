#!/usr/bin/env bash
set -euo pipefail

echo "==> Installing Claude Code / Agent Skills & Tools for ProductMend..."

echo "[1/5] Installing SolidJS v2 agent skills..."
npx --yes skills add khmm12/solidjs-v2-skills

echo "[2/5] Installing Impeccable anti-slop UI skill (enable the design hook when prompted)..."
npx --yes impeccable install

echo "[3/5] Installing Vercel Web Interface Guidelines skill..."
npx --yes skills add https://github.com/vercel-labs/agent-skills --skill web-design-guidelines

echo "[4/5] Installing Vercel UI SDK skill..."
npx --yes skills@latest add vercel-labs/ui --skill ui-sdk

echo "[5/5] Installing Vercel agent-browser CLI + discovery skill..."
npm install -g agent-browser
agent-browser install
npx --yes skills add vercel-labs/agent-browser

echo ""
echo "==> Done! Next steps inside Claude Code (launched via 'nexus claude'):"
echo "    1. Reload Claude Code so hooks & skills activate."
echo "    2. Run: /impeccable init"
echo "    3. Run: agent-browser skills get core"
echo "    4. Verify live docs for turso (Rust), solid-js@2.x, @ui-sdk/solid, and Fireworks API."
