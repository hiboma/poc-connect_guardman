# Production Readiness 改善

## 背景

connect_guard を production 環境で使用するにあたり、以下の問題がありました。

- `eprintln!` はシグナルセーフでありません
- ログレベルの制御手段がありません
- panic 時の動作が未定義です

## 決定事項

### シグナルセーフなログモジュール (`src/log.rs`)

`eprintln!` を排除し、`libc::write(2, ...)` ベースの stderr 書き込みに統一しました。

- `StackBuf`（512 バイト固定バッファ）でヒープアロケーションを行いません
- IP アドレス・ポート番号・fd の文字列化に `format!` を使用しません
- 環境変数 `CONNECT_GUARD_LOG` で以下の 4 段階を制御します

| レベル | 出力内容 |
|--------|----------|
| `none` | 一切出力しません |
| `error` | 設定読み込み失敗、dlsym 失敗（デフォルト） |
| `info` | 上記 + ALLOW/DENY の判定結果 |
| `debug` | 上記 + 設定ロード詳細、パススルー判定 |

### panic 防止 (`src/lib.rs`)

`connect` 関数の処理を `connect_inner` に分離し、最外周を `std::panic::catch_unwind(AssertUnwindSafe(...))` でラップしました。panic 時は `EACCES` で拒否します（フェイルクローズ）。

`Cargo.toml` に `panic = "unwind"` を明示的に指定し、`catch_unwind` が機能することを保証します。

### ポート検索の高速化 (`src/config.rs`)

`Rule.ports` を `Vec<u16>` から `HashSet<u16>` に変更し、`contains` の計算量を O(n) から O(1) にしました。

## 変更対象ファイル

| ファイル | 変更内容 |
|---------|---------|
| `src/log.rs` | 新設 |
| `src/lib.rs` | catch_unwind ラップ + ログ置き換え |
| `src/config.rs` | HashSet 化 + ログ置き換え |
| `src/original.rs` | ログ置き換え |
| `Cargo.toml` | `panic = "unwind"` 追加 |
| `docker-compose.yml` | `CONNECT_GUARD_LOG=info` 追加 |
