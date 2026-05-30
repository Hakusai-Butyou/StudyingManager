
# 末尾に & をつけることでバックグラウンドで同時起動
export RUST_BACKTRACE=1
trap 'echo "プロセスを停止しています..."; kill $PID1 $PID2 2>/dev/null; exit' INT TERM
cd backend
cargo run &
PID1=$!
cd ..
cd frontend
npm run dev &
PID2=$!
cd ..

# どちらかのプロセスが終了するまで待機（Ctrl+Cで止めるため）
wait