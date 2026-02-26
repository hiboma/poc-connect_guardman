<p align="center">
  <img src="logo.png" width="300" alt="connect_guardman logo">
</p>

# connect_guard

`LD_PRELOAD` で `connect(2)` をフックし、YAML で定義した CIDR + ポートのホワイトリストに一致する TCP 接続のみ許可する共有ライブラリです。

## 対応環境

- Linux x86_64 (glibc)

## ビルド

```bash
# cargo-zigbuild によるクロスコンパイル (macOS 等から)
make build

# Linux 上でネイティブビルドする場合
make CARGO_CMD='cargo build'
```

`./libconnect_guard.so` が生成されます。

### ビルド要件

- Rust (edition 2021)
- クロスコンパイル時: [cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild) + zig

## 使い方

```bash
CONNECT_GUARD_CONFIG=./config.yaml LD_PRELOAD=./libconnect_guard.so <command>
```

```bash
# 例: 10.0.0.0/8 の 80,443 が許可されている場合
CONNECT_GUARD_CONFIG=./config.yaml LD_PRELOAD=./libconnect_guard.so curl http://10.0.0.1:80
# -> connect_guard: ALLOW fd=5 -> 10.0.0.1:80

CONNECT_GUARD_CONFIG=./config.yaml LD_PRELOAD=./libconnect_guard.so curl http://8.8.8.8:53
# -> connect_guard: DENY fd=5 -> 8.8.8.8:53
# -> curl: (7) Failed to connect to 8.8.8.8 port 53: Permission denied
```

## 設定ファイル

環境変数 `CONNECT_GUARD_CONFIG` で YAML ファイルのパスを指定します。

```yaml
allowed_cidr_and_port:
  - cidr: "10.0.0.0/8"
    ports:
      - 80
      - 443
  - cidr: "192.168.1.0/24"
    ports:
      - 22
      - 3306
```

`cidr` に対して `ports` を列挙する構造です。CIDR とポートの両方に一致する TCP 接続のみ許可されます。

## フィルタリング動作

| 条件 | 動作 |
|------|------|
| TCP + CIDR/ポート一致 | 許可 |
| TCP + 不一致 | `EACCES` で拒否 |
| UDP (DNS 等) | パススルー |
| AF_UNIX, AF_NETLINK 等 | パススルー |
| 設定ファイル読み込み失敗 | 全 TCP 接続を拒否 (フェイルクローズ) |
| `CONNECT_GUARD_CONFIG` 未設定 | 全 TCP 接続を拒否 (フェイルクローズ) |

- IPv4-mapped IPv6 アドレス (`::ffff:10.0.0.1`) は IPv4 に正規化してから照合します
- ログは stderr に出力します

## テスト

```bash
# 単体テスト
make test

# Docker による結合テスト (Ubuntu 24.04 amd64)
make docker-test

# Docker コンテナ内で手動テスト
docker compose run --rm --entrypoint /bin/bash test
```

## ファイル構成

```
├── Cargo.toml
├── Makefile
├── Dockerfile
├── docker-compose.yml
├── config.yaml            # サンプル設定
├── test.sh                # 結合テストスクリプト
└── src/
    ├── lib.rs             # connect フック関数
    ├── config.rs          # YAML 読み込み + CIDR マッチング
    ├── sockaddr.rs        # sockaddr 解析
    └── original.rs        # dlsym(RTLD_NEXT) で元の connect を取得
```
