#!/data/data/com.termux/files/usr/bin/env bash
# Rust Phoenix MediaPlayer helper for Termux.
#   bash phoenix.sh setup     first time: create the GitHub repo, set up git, push
#   bash phoenix.sh update    take the newest rust-phoenix-mediaplayer-v*.zip from Downloads, apply it, push (CI builds the APK)
#   bash phoenix.sh release   publish a GitHub release with the APK and notes since the last release
set -e
OWNER="astracore0"; REPO="rust-phoenix-mediaplayer"
DIR="${PHOENIX_DIR:-/sdcard/Download/rust-phoenix}"
DL="${PHOENIX_ZIPS:-/sdcard/Download}"
ver() { grep -m1 '^version' "$DIR/Cargo.toml" | sed -E 's/.*"([^"]+)".*/\1/'; }

setup() {
  command -v git >/dev/null || pkg install -y git
  command -v gh  >/dev/null || pkg install -y gh unzip
  gh auth status >/dev/null 2>&1 || gh auth login
  git config --global --add safe.directory "$DIR" 2>/dev/null || true
  mkdir -p "$DIR"; cd "$DIR"
  Z=$(ls -t "$DL"/rust-phoenix-mediaplayer-v*.zip 2>/dev/null | head -1)
  [ -n "$Z" ] || { echo "Put rust-phoenix-mediaplayer-v*.zip in $DL first."; exit 1; }
  [ -f Cargo.toml ] || unzip -qo "$Z" -d "$DIR"
  [ -d .git ] || { git init -q -b main; git config user.name "AstraCore0"; git config user.email "astracore0@users.noreply.github.com"; }
  git add -A; git commit -qm "Rust Phoenix MediaPlayer $(ver)" || true
  if ! gh repo view "$OWNER/$REPO" >/dev/null 2>&1; then
    gh repo create "$OWNER/$REPO" --public --source . --remote origin --description "Rust Phoenix MediaPlayer: a fast offline video player written fully in Rust" --push
  else
    git remote get-url origin >/dev/null 2>&1 || git remote add origin "https://github.com/$OWNER/$REPO.git"
    git push -u origin main
  fi
  echo "Repo ready: https://github.com/$OWNER/$REPO"
}

update() {
  cd "$DIR"
  Z=$(ls -t "$DL"/rust-phoenix-mediaplayer-v*.zip 2>/dev/null | head -1)
  [ -n "$Z" ] || { echo "No rust-phoenix-mediaplayer-v*.zip in $DL"; exit 1; }
  echo "Using $(basename "$Z")"
  # replace the files but keep .git and build output
  find . -mindepth 1 -maxdepth 1 ! -name .git ! -name target -exec rm -rf {} +
  unzip -qo "$Z" -d "$DIR"
  git add -A
  if git diff --cached --quiet; then echo "Nothing changed."; else git commit -qm "Rust Phoenix MediaPlayer $(ver)"; fi
  git push -q origin "$(git rev-parse --abbrev-ref HEAD)"
  echo "Pushed v$(ver). Build: gh run watch  (or https://github.com/$OWNER/$REPO/actions)"
}

release() {
  cd "$DIR"; V=$(ver)
  PREV=$(gh release list --exclude-drafts --limit 1 --json tagName --jq '.[0].tagName' 2>/dev/null || true)
  [ "v$V" != "$PREV" ] || { echo "v$V is already released. Bump the version first."; exit 1; }
  git push -q origin "$(git rev-parse --abbrev-ref HEAD)" 2>/dev/null || true
  gh workflow run ci.yml -f release=true
  sleep 10
  RUN=$(gh run list --workflow ci.yml --limit 1 --json databaseId --jq '.[0].databaseId')
  gh run watch "$RUN" --exit-status || { echo "Build failed: gh run view $RUN --log-failed"; exit 1; }
  echo "Released: $(gh release view "v$V" --json url --jq .url)"
}

case "${1:-}" in setup) setup;; update) update;; release) release;; *) echo "Usage: bash phoenix.sh setup | update | release"; exit 1;; esac
