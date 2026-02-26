# CLAUDE.md

## プロジェクト概要

`connect_guard` は `LD_PRELOAD` で `connect(2)` をフックし、YAML で定義した CIDR + ポートのホワイトリストに一致する TCP 接続のみ許可する共有ライブラリです。Rust で実装し、Linux x86_64 のみを対象とします。

## ビルド

```bash
make build                      # cargo zigbuild によるクロスコンパイル
make CARGO_CMD='cargo build'    # Linux ネイティブビルド
```

## テスト

```bash
make test         # 単体テスト (cargo test)
make docker-test  # Docker 結合テスト (Ubuntu 24.04 amd64)
```

## ファイル構成

- `src/lib.rs` — `#[no_mangle] pub unsafe extern "C" fn connect` エントリポイント
- `src/config.rs` — YAML 読み込み (`serde_yaml_ng`) + CIDR マッチング (`ipnet`)
- `src/sockaddr.rs` — `sockaddr` 解析 (AF_INET/AF_INET6)、IPv4-mapped IPv6 正規化
- `src/original.rs` — `dlsym(RTLD_NEXT, "connect")` で元の connect を取得、`OnceLock` でキャッシュ
- `config.yaml` — サンプル設定ファイル
- `test.sh` — Docker 結合テストスクリプト

## 設計上の注意点

- `crate-type = ["cdylib"]` で C ABI 互換の .so を生成します
- `std::sync::OnceLock` で設定読み込みと dlsym の結果をキャッシュします（外部クレート不要）
- TCP (`SOCK_STREAM`) のみフィルタリングし、UDP / AF_UNIX / AF_NETLINK はパススルーします
- 設定読み込み失敗時はフェイルクローズ（全 TCP 接続拒否）です
- `eprintln!` で stderr にログ出力します
- `libc::__errno_location()` は Linux glibc 固有の API です
- 設定ファイルはローカルファイルシステムに配置します（NFS 上では再帰呼び出しの可能性があるため）
