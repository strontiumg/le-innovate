#!/bin/sh
set -eu

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
SKILL_SRC="$SCRIPT_DIR/.agents/skills/le-innovate"

usage() {
  cat <<'EOF'
Install the le-innovate skill into an AI agent or AI IDE.

Usage:
  ./install.sh --host <antigravity-global|antigravity|claude-code|codex|cursor|agents> [--dest <project-dir>]
  ./install.sh --target <exact-destination-dir>

Examples:
  ./install.sh --host antigravity-global
  ./install.sh --host antigravity --dest /path/to/your-project
  ./install.sh --host claude-code --dest /path/to/your-project
  ./install.sh --host codex --dest /path/to/your-project
  ./install.sh --host cursor --dest /path/to/your-project
  ./install.sh --target ~/.custom-agent/skills/le-innovate
EOF
}

HOST=""
DEST=""
TARGET=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --host)
      [ "$#" -ge 2 ] || { echo "ERROR: --host requires a value" >&2; exit 2; }
      HOST="$2"
      shift 2
      ;;
    --dest)
      [ "$#" -ge 2 ] || { echo "ERROR: --dest requires a value" >&2; exit 2; }
      DEST="$2"
      shift 2
      ;;
    --target)
      [ "$#" -ge 2 ] || { echo "ERROR: --target requires a value" >&2; exit 2; }
      TARGET="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "ERROR: unknown argument '$1'" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if [ ! -f "$SKILL_SRC/SKILL.md" ]; then
  echo "ERROR: skill source not found at $SKILL_SRC" >&2
  exit 1
fi

if [ -z "$TARGET" ]; then
  BASE="${DEST:-$(pwd)}"
  case "$HOST" in
    antigravity-global)
      TARGET="$HOME/.gemini/config/skills/le-innovate"
      ;;
    antigravity|agents)
      TARGET="$BASE/.agents/skills/le-innovate"
      ;;
    claude-code)
      TARGET="$BASE/.claude/skills/le-innovate"
      ;;
    codex)
      TARGET="$BASE/.codex/skills/le-innovate"
      ;;
    cursor)
      TARGET="$BASE/.cursor/skills/le-innovate"
      ;;
    "")
      echo "ERROR: specify --host or --target" >&2
      usage >&2
      exit 2
      ;;
    *)
      echo "ERROR: unsupported host '$HOST'" >&2
      usage >&2
      exit 2
      ;;
  esac
fi

case "$TARGET" in
  ""|"/"|"$HOME")
    echo "ERROR: refusing unsafe target path '$TARGET'" >&2
    exit 2
    ;;
esac

if [ -e "$TARGET" ] && [ ! -f "$TARGET/SKILL.md" ]; then
  echo "ERROR: '$TARGET' exists and does not look like an existing skill directory (missing SKILL.md)." >&2
  echo "Choose a clean destination path ending in /le-innovate." >&2
  exit 1
fi

mkdir -p "$(dirname -- "$TARGET")"
rm -rf "$TARGET"
cp -R "$SKILL_SRC" "$TARGET"

echo "Installed le-innovate to: $TARGET"
echo "Verify catalog with:"
echo "  python3 \"$TARGET/scripts/validate_catalog.py\""
