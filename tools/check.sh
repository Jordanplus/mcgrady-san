#!/bin/bash
# 一鍵檢查。任何一項失敗就 exit 1；環境沒有的項目會印 SKIP，不會假裝通過。
# 互不相依的步驟同時跑，結果照固定順序印出。
cd "$(dirname "$0")/.." || exit 1
export PATH="$PATH:$HOME/.cargo/bin"
manifest=rust/Cargo.toml
tmp=$(mktemp -d) || exit 1
names=(); pids=(); skipped=0; skips=""
set -m  # 每一步各自一個程序群組，中斷時才停得乾淨
cleanup() { for p in "${pids[@]}"; do kill -- "-$p" 2>/dev/null; done; rm -rf "$tmp"; }
trap cleanup EXIT
trap 'exit 130' INT TERM

godot=""
for g in "$HOME/Applications/Godot.app" /Applications/Godot.app; do
  [ -x "$g/Contents/MacOS/Godot" ] && godot="$g/Contents/MacOS/Godot" && break
done
echo "rustc：$(rustc --version 2>/dev/null || echo 沒裝)"
echo "Godot：$([ -n "$godot" ] && perl -e 'alarm 20; exec @ARGV' "$godot" --headless --version 2>/dev/null || echo 沒裝)"

# 每一步的最後一行輸出會印在結果列，有測試的步驟要在那裡寫出條數。
step() {
  local i=${#names[@]}
  names+=("$1"); shift
  "$@" >"$tmp/$i" 2>&1 </dev/null &
  pids+=($!)
}
skip() { skipped=$((skipped + 1)); skips+="SKIP  $1（$2）"$'\n'; }

cargo_test() {
  local log
  log=$(cargo test --manifest-path "$manifest" --workspace --no-fail-fast 2>&1) || { echo "$log"; return 1; }
  awk '/^test result:/ { n += $4 } END { print n + 0 " 條通過"; exit n == 0 }' <<<"$log" || { echo "$log"; echo "沒有跑到任何測試"; return 1; }
}

# 架構紅線：core 是純 Rust，連開發與建置用的相依都不得牽到 godot（ADR-017）。
check_core_deps() {
  local tree names
  tree=$(cargo tree --manifest-path "$manifest" -p mcgrady-san-core --all-features -e normal,build,dev --target all --prefix none 2>&1) || { echo "$tree"; return 1; }
  names=$(awk '{ print $1 }' <<<"$tree" | sort -u)  # 只比對套件名，路徑裡有 godot 不算
  if grep -E 'godot|gdext' <<<"$names"; then echo "mcgrady-san-core 不得相依 godot"; return 1; fi
  echo "$(wc -l <<<"$names" | tr -d ' ') 個套件，不含 godot"
}

# --import 有錯也回 exit 0，所以要看輸出；加時限是因為 Godot 出錯會跳對話框等人按。
# 只涵蓋專案設定與資源載入，不檢查 GDScript 語法。
check_godot() {
  local log
  log=$(perl -e 'alarm 60; exec @ARGV' "$godot" --headless --path game --import 2>&1) || { echo "$log"; echo "Godot 異常結束或超過 60 秒"; return 1; }
  if grep -q "ERROR:" <<<"$log"; then grep -A2 "ERROR:" <<<"$log"; return 1; fi
  echo "匯入無 ERROR（不含 GDScript 語法檢查）"
}

# 橋接層要先編好，Godot 匯入時才載得到動態庫，所以兩步放在同一串。
check_bridge() {
  local log
  log=$(perl -e 'alarm 60; exec @ARGV' "$godot" --headless --path game --script res://tests/bridge_probe.gd 2>&1) || { echo "$log"; echo "橋接探針失敗或超過 60 秒"; return 1; }
  if grep -q "ERROR:" <<<"$log" || ! grep -q "BRIDGE_PROBE PASS" <<<"$log"; then echo "$log"; return 1; fi
  echo "Rust 動態庫已載入，1 條通過"
}
# 載入場景並模擬滑鼠點擊；GDScript 的語法與執行錯誤也會在這裡出現。
check_board() {
  local log
  log=$(perl -e 'alarm 60; exec @ARGV' "$godot" --headless --path game --script res://tests/debug_board_check.gd 2>&1) || { echo "$log"; echo "2D 棋盤驗證失敗或超過 60 秒"; return 1; }
  if grep -q "ERROR:" <<<"$log" || ! grep "DEBUG_BOARD PASS" <<<"$log"; then echo "$log"; return 1; fi
}
check_godot_all() {
  cargo build --manifest-path "$manifest" -p mcgrady-san-gdext 2>&1 || return 1
  # 全新快取時，Godot 4.6.3 在匯入途中才發現擴充會於收尾崩潰（signal 11）；先登錄，讓它啟動時就載入。
  if [ ! -f game/.godot/extension_list.cfg ]; then
    mkdir -p game/.godot && echo "res://mcgrady_san.gdextension" >game/.godot/extension_list.cfg
  fi
  check_godot >"$tmp/import" 2>&1 || { cat "$tmp/import"; return 1; }
  check_bridge || return 1
  check_board || return 1
}

step "資料驗證" python3 tools/validate_data.py
step "驗證器反向測試" python3 tools/test_validate_data.py
step "文件連結" python3 tools/check_links.py
if command -v cargo >/dev/null; then
  step "cargo fmt" cargo fmt --manifest-path "$manifest" --all --check
  step "cargo clippy" cargo clippy --manifest-path "$manifest" --workspace --all-targets -- -D warnings
  step "cargo test" cargo_test
  step "core 相依樹" check_core_deps
else
  skip "Rust" "這台沒裝 cargo"
fi
if [ -n "$godot" ] && command -v cargo >/dev/null; then
  step "Godot 匯入、橋接與 2D 棋盤" check_godot_all
else
  skip "Godot 匯入、橋接與 2D 棋盤" "需要 Godot 與 cargo"
fi

passed=0; failed=0
for i in "${!pids[@]}"; do
  if wait "${pids[$i]}"; then
    passed=$((passed + 1)); echo "PASS  ${names[$i]} — $(tail -1 "$tmp/$i")"
  else
    failed=$((failed + 1)); echo "FAIL  ${names[$i]}"; cat "$tmp/$i"
  fi
done
printf '%s' "$skips"
echo "---- PASS $passed / FAIL $failed / SKIP $skipped"
[ "$failed" -eq 0 ]
