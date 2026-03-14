# macOS 対応

## 背景

connect_guard は Linux x86_64 (glibc) のみをサポートしていました。macOS でも同様の `connect(2)` フックを実現するため、技術調査と実装を行いました。

## Linux と macOS の仕組みの違い

### ライブラリインジェクション

| 項目 | Linux | macOS |
|------|-------|-------|
| 環境変数 | `LD_PRELOAD` | `DYLD_INSERT_LIBRARIES` |
| 共有ライブラリ拡張子 | `.so` | `.dylib` |
| フック方式 | シンボル上書き (`#[no_mangle]`) | `__DATA,__interpose` セクション |
| 元の関数の取得 | `dlsym(RTLD_NEXT, "connect")` | `libc::connect` 直接呼び出し |
| セキュリティ制約 | 通常なし | SIP により制限あり |

### macOS ではシンボル上書きが効かない理由

macOS の `dyld` はデフォルトで **two-level namespace** を使用します。各シンボルに定義元ライブラリの情報が含まれるため、`DYLD_INSERT_LIBRARIES` で同名シンボルをエクスポートしてもバイナリ側の `connect` 呼び出しは上書きされません。

`DYLD_FORCE_FLAT_NAMESPACE=1` を設定してもシステムライブラリ (dyld shared cache) 内のシンボルには効きません。

### dyld interpose 方式

macOS で関数をフックするには、`__DATA,__interpose` セクションにインターポーズテーブルを配置します。

```
__DATA,__interpose セクション:
  [0] 置き換え関数のアドレス (connect_guard_interposed_connect)
  [1] 元の関数のアドレス (connect)
```

dyld はプロセス起動時にこのテーブルを読み取り、`connect` の呼び出しを全て `connect_guard_interposed_connect` に置き換えます。置き換え関数内で `libc::connect` を呼ぶと、dyld により元の実装が呼ばれます（再帰しません）。

## 実装

### errno の設定

Linux と macOS でスレッドローカル errno へのアクセス方法が異なります。

```rust
#[cfg(target_os = "linux")]
unsafe fn set_errno(e: c_int) { *libc::__errno_location() = e; }

#[cfg(target_os = "macos")]
unsafe fn set_errno(e: c_int) { *libc::__error() = e; }
```

### 元の connect の呼び出し

```rust
// Linux: dlsym(RTLD_NEXT) で取得した関数ポインタ経由
#[cfg(target_os = "linux")]
unsafe fn call_original_connect(...) -> c_int {
    let original = original::get_original_connect();
    original(sockfd, addr, addrlen)
}

// macOS: libc::connect を直接呼び出し（dyld interpose により元の実装に解決）
#[cfg(target_os = "macos")]
unsafe fn call_original_connect(...) -> c_int {
    libc::connect(sockfd, addr, addrlen)
}
```

### interpose テーブルの登録

Rust の `#[link_section]` と `#[used]` 属性を使用して `__DATA,__interpose` セクションに配置します。

```rust
#[repr(C)]
pub struct InterposePair(pub *const (), pub *const ());
unsafe impl Sync for InterposePair {}

#[used]
#[link_section = "__DATA,__interpose"]
static INTERPOSE_CONNECT: InterposePair = InterposePair(
    connect_guard_interposed_connect as *const (),
    libc::connect as *const (),
);
```

`*const ()` は `Sync` を実装しないため、`InterposePair` ラッパーで `unsafe impl Sync` を行います。interpose テーブルはプロセスロード時に dyld が読み取るだけなので安全です。

`global_asm!` による `.section __DATA,__interpose` 定義は、LTO 有効時にセクションが除去される問題があったため、`#[link_section]` 方式を採用しました。

## SIP (System Integrity Protection) の制約

macOS では SIP により `DYLD_INSERT_LIBRARIES` の適用範囲が制限されます。

### 適用できないバイナリ

- `/usr/bin/` 配下のシステムバイナリ (curl, python3, ruby 等)
- Apple 署名付きバイナリ
- setuid / setgid ビット付きバイナリ

### 適用できるバイナリ

- Homebrew でインストールしたバイナリ (`/opt/homebrew/bin/` 等)
- ユーザがビルドしたバイナリ

### 確認方法

```bash
# SIP の状態を確認します
csrutil status

# バイナリが制限付きかどうかを確認します
codesign -d --entitlements - /usr/bin/curl
```

## 変更対象ファイル

| ファイル | 変更内容 |
|---------|---------|
| `src/lib.rs` | `set_errno` / `call_original_connect` の `cfg` 分岐、interpose テーブル登録 |
| `Makefile` | macOS ターゲット・出力ファイル名の自動検出 |
| `README.md` | macOS の使用方法と SIP 制約を追記 |

変更不要: `Cargo.toml`, `src/original.rs` (Linux 専用), `src/sockaddr.rs`, `src/config.rs`, `src/log.rs`
