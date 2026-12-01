#!/data/data/com.termux/files/usr/bin/env bash
set -e

OWNER="astracore0"
REPO="Rust_Phoenix-MediaPlayer"
SRC_DIR="/sdcard/Download/rust-phoenix"
WORK_DIR="$HOME/rust-phoenix-git"
DL_DIR="/sdcard/Download"
WORKFLOW="android.yml"

# Clean palette (no bold)
SKY_BLUE='\033[0;36m'
WHITE='\033[0;37m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
RED='\033[0;31m'
MUTED='\033[0;90m'
RESET='\033[0m'

ver() {
  grep -m1 '^version' "$WORK_DIR/Cargo.toml" 2>/dev/null | sed -E 's/.*"([^"]+)".*/\1/' || echo "0.1.0"
}

sync_clean_source() {
  mkdir -p "$WORK_DIR"
  # Wipe old files in WORK_DIR except .git
  find "$WORK_DIR" -mindepth 1 -maxdepth 1 ! -name ".git" -exec rm -rf {} +

  # Check if a newer zip exists in Download, otherwise sync from SRC_DIR
  Z=$(ls -t "$DL_DIR"/rust-phoenix-mediaplayer-v*.zip 2>/dev/null | head -1)
  if [ -n "$Z" ] && [ ! -f "$SRC_DIR/Cargo.toml" ]; then
    echo -e "${MUTED}• Extracting $(basename "$Z")...${RESET}"
    unzip -qo "$Z" -d "$WORK_DIR"
  else
    cp -r "$SRC_DIR"/. "$WORK_DIR"/
  fi

  # Fix submodule error: remove any nested .git folders inside subdirectories
  find "$WORK_DIR" -mindepth 2 -name ".git" -exec rm -rf {} +
  rm -rf "$WORK_DIR/target"
}

setup() {
  echo -e "${SKY_BLUE}╭── Rust Phoenix GitHub Setup ─────────────────────────╮${RESET}"
  echo -e "${SKY_BLUE}│${RESET}  ${MUTED}Repository:${RESET} ${WHITE}$OWNER/$REPO${RESET}"
  echo -e "${SKY_BLUE}╰──────────────────────────────────────────────────────╯${RESET}"

  command -v git >/dev/null || pkg install -y git
  command -v gh  >/dev/null || pkg install -y gh unzip
  gh auth status >/dev/null 2>&1 || gh auth login

  sync_clean_source
  cd "$WORK_DIR"

  if [ ! -d .git ]; then
    git init -q -b main
    git config user.name "AstraCore0"
    git config user.email "astracore0@users.noreply.github.com"
  fi

  git add -A
  git commit -qm "Initial commit: Rust Phoenix MediaPlayer v$(ver)" || true

  if ! gh repo view "$OWNER/$REPO" >/dev/null 2>&1; then
    echo -e "${YELLOW}• Creating GitHub repository $OWNER/$REPO...${RESET}"
    gh repo create "$OWNER/$REPO" --public --source . --remote origin \
      --description "Rust Phoenix MediaPlayer: a fast offline video player written in Rust" --push
  else
    git remote get-url origin >/dev/null 2>&1 || git remote add origin "https://github.com/$OWNER/$REPO.git"
    git branch -M main
    git push -u origin main --force
  fi

  echo -e "${GREEN}✔ Repo Ready:${RESET} ${WHITE}https://github.com/$OWNER/$REPO${RESET}"
}

build_and_download() {
  cd "$WORK_DIR"
  echo -e "${SKY_BLUE}• Triggering workflow ($WORKFLOW)...${RESET}"
  gh workflow run "$WORKFLOW" 2>/dev/null || true
  sleep 6

  RUN_ID=$(gh run list --workflow "$WORKFLOW" --limit 1 --json databaseId --jq '.[0].databaseId' 2>/dev/null || true)
  if [ -z "$RUN_ID" ]; then
    echo -e "${RED}✖ Could not find active run for $WORKFLOW. Check .github/workflows/$WORKFLOW${RESET}"
    exit 1
  fi

  echo -e "${MUTED}• Watching GitHub Actions Run #$RUN_ID...${RESET}"
  gh run watch "$RUN_ID" --exit-status || {
    echo -e "${RED}✖ Build failed! View logs:${RESET} gh run view $RUN_ID --log-failed"
    exit 1
  }

  TMP_ART="$HOME/.phoenix_apk_tmp"
  rm -rf "$TMP_ART" && mkdir -p "$TMP_ART"
  echo -e "${SKY_BLUE}• Downloading build artifacts...${RESET}"
  gh run download "$RUN_ID" -D "$TMP_ART"

  APK_COUNT=0
  while IFS= read -r apk; do
    base_apk=$(basename "$apk")
    out_apk="$DL_DIR/Rust_Phoenix-MediaPlayer-v$(ver)-$base_apk"
    cp "$apk" "$out_apk"
    echo -e "${GREEN}✔ Saved APK:${RESET} ${WHITE}$out_apk${RESET}"
    APK_COUNT=$((APK_COUNT + 1))
  done < <(find "$TMP_ART" -type f -name "*.apk")

  rm -rf "$TMP_ART"
  if [ "$APK_COUNT" -eq 0 ]; then
    echo -e "${YELLOW}• Workflow succeeded, but no .apk artifact was found in run #$RUN_ID.${RESET}"
  fi
}

update() {
  sync_clean_source
  cd "$WORK_DIR"
  git add -A
  if git diff --cached --quiet; then
    echo -e "${MUTED}• No code changes detected, pushing existing branch...${RESET}"
  else
    git commit -qm "Update Rust Phoenix MediaPlayer v$(ver)"
  fi
  git push -u origin main
  echo -e "${GREEN}✔ Pushed v$(ver) to GitHub.${RESET}"
  build_and_download
}

case "${1:-}" in
  setup)
    setup
    build_and_download
    ;;
  update|build)
    update
    ;;
  apk)
    build_and_download
    ;;
  *)
    echo -e "${SKY_BLUE}Usage:${RESET}"
    echo -e "  pxs setup   ${MUTED}# Create repo, push code, run android.yml & download APK${RESET}"
    echo -e "  pxs update  ${MUTED}# Sync latest changes, push, build & download APK${RESET}"
    echo -e "  pxs apk     ${MUTED}# Trigger android.yml on current repo & download APK${RESET}"
    exit 1
    ;;
esac
