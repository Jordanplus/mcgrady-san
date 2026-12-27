#!/bin/bash
# 一鍵檢查。任何一項失敗就 exit 1；環境沒有的項目會印 SKIP，不會假裝通過。
cd "$(dirname "$0")/.." || exit 1
export PATH="$PATH:$HOME/.cargo/bin"
failed=0; skipped=0; passed=0

step() {
  local name="$1"; shift
  if out=$("$@" 2>&1); then
    passed=$((passed + 1)); echo "PASS  $name — $(echo "$out" | tail -1)"
  else
    failed=$((failed + 1)); echo "FAIL  $name"; echo "$out"
  fi
}
skip() { skipped=$((skipped + 1)); echo "SKIP  $1（$2）"; }

step "資料驗證" python3 tools/validate_data.py
step "驗證器反向測試" python3 tools/test_validate_data.py
step "文件連結" python3 tools/check_links.py

if [ -f rust/Cargo.toml ]; then
  step "cargo fmt" cargo fmt --manifest-path rust/Cargo.toml --all --check
  step "cargo clippy" cargo clippy --manifest-path rust/Cargo.toml --workspace --all-targets -- -D warnings
  step "cargo test" cargo test --manifest-path rust/Cargo.toml --workspace
else
  skip "Rust" "rust/Cargo.toml 尚未建立，P1-1 才有"
fi

# --import 有錯也回 exit 0，所以要看輸出；加時限是因為 Godot 出錯會跳對話框等人按。
# 只涵蓋專案設定與資源載入，不檢查 GDScript 語法。
check_godot() {
  local log
  log=$(perl -e 'alarm 60; exec @ARGV' "$godot" --headless --path game --import 2>&1) || { echo "$log"; echo "Godot 異常結束或超過 60 秒"; return 1; }
  if grep -q "ERROR:" <<<"$log"; then grep -A2 "ERROR:" <<<"$log"; return 1; fi
  echo "匯入無 ERROR（不含 GDScript 語法檢查）"
}
godot=""
for g in "$HOME/Applications/Godot.app" /Applications/Godot.app; do
  [ -x "$g/Contents/MacOS/Godot" ] && godot="$g/Contents/MacOS/Godot" && break
done
if [ -n "$godot" ]; then
  step "Godot 匯入" check_godot
else
  skip "Godot 匯入" "這台沒裝 Godot"
fi

echo "---- PASS $passed / FAIL $failed / SKIP $skipped"
[ "$failed" -eq 0 ]
