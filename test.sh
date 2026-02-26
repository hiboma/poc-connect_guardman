#!/bin/bash
set -euo pipefail

PASS=0
FAIL=0

run_test() {
    local description="$1"
    local expect="$2" # "allow" or "deny"
    shift 2

    echo -n "TEST: ${description} ... "

    # LD_PRELOAD と設定は環境変数から継承されます
    if "$@" >/dev/null 2>&1; then
        if [ "$expect" = "allow" ]; then
            echo "OK (connected, expected allow)"
            PASS=$((PASS + 1))
        else
            echo "FAIL (connected, expected deny)"
            FAIL=$((FAIL + 1))
        fi
    else
        if [ "$expect" = "deny" ]; then
            echo "OK (rejected, expected deny)"
            PASS=$((PASS + 1))
        else
            echo "FAIL (rejected, expected allow)"
            FAIL=$((FAIL + 1))
        fi
    fi
}

echo "=== connect_guard integration test ==="
echo "Config: ${CONNECT_GUARD_CONFIG}"
echo "LD_PRELOAD: ${LD_PRELOAD}"
echo ""

# --- 拒否されるテスト ---
# 8.8.8.8:53 は config.yaml のどの CIDR にも該当しません
run_test "deny: 8.8.8.8:53 (not in any CIDR)" deny \
    curl -s --connect-timeout 3 http://8.8.8.8:53

# 93.184.216.34:80 (example.com) はグローバル IP です
run_test "deny: 93.184.216.34:80 (global IP)" deny \
    curl -s --connect-timeout 3 http://93.184.216.34:80

# 10.0.0.1:22 は 10.0.0.0/8 に該当しますがポート 22 は許可リストにありません
run_test "deny: 10.0.0.1:22 (CIDR match, port mismatch)" deny \
    curl -s --connect-timeout 3 http://10.0.0.1:22

# --- 環境変数なしのフェイルクローズテスト ---
echo -n "TEST: deny: fail-close when no config ... "
if env -u CONNECT_GUARD_CONFIG LD_PRELOAD=/work/libconnect_guard.so \
    curl -s --connect-timeout 3 http://10.0.0.1:80 >/dev/null 2>&1; then
    echo "FAIL (connected, expected deny)"
    FAIL=$((FAIL + 1))
else
    echo "OK (rejected, expected deny)"
    PASS=$((PASS + 1))
fi

# --- AF_UNIX パススルーテスト ---
# python3 で Unix ドメインソケットの疎通を確認します
echo -n "TEST: allow: AF_UNIX passthrough ... "
SOCK_PATH="/tmp/test_connect_guard.sock"
rm -f "$SOCK_PATH"
python3 -c "
import socket, os, sys, threading

path = '${SOCK_PATH}'
srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
srv.bind(path)
srv.listen(1)
srv.settimeout(3)

def server():
    try:
        conn, _ = srv.accept()
        conn.sendall(b'ok')
        conn.close()
    except:
        pass
    finally:
        srv.close()
        os.unlink(path)

t = threading.Thread(target=server)
t.start()

cli = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
cli.connect(path)
data = cli.recv(16)
cli.close()
t.join()

sys.exit(0 if data == b'ok' else 1)
" 2>/dev/null
if [ $? -eq 0 ]; then
    echo "OK (AF_UNIX connected)"
    PASS=$((PASS + 1))
else
    echo "FAIL (AF_UNIX blocked)"
    FAIL=$((FAIL + 1))
fi

echo ""
echo "=== Results: ${PASS} passed, ${FAIL} failed ==="

if [ "$FAIL" -gt 0 ]; then
    exit 1
fi
