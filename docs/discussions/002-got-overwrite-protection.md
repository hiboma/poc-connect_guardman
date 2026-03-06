# GOT 上書きによるフックバイパスの防御

## 背景

LD_PRELOAD によるフックは、GOT (Global Offset Table) のエントリを上書きすることでバイパスできます。攻撃者が `mprotect` で GOT を書き込み可能にし、元の libc `connect` のアドレスに書き戻すと、connect_guard のフックが無効化されます。

## 調査結果

Rust コンパイラはデフォルトで `-z relro -z now` をリンカに渡すため、libconnect_guard.so は **Full RELRO** でビルドされています。

```
$ readelf -l libconnect_guard.so | grep -A1 RELRO
  GNU_RELRO      0x000000000006cdf0 ...
                 .data.rel.ro .init_array .dynamic .got .got.plt .relro_padding

$ readelf -d libconnect_guard.so | grep BIND
 0x000000000000001e (FLAGS)              BIND_NOW
```

Full RELRO の場合の動作は以下の通りです。

- 動的リンカがロード時にすべてのシンボル解決を完了します
- GOT を読み取り専用にマークします
- プロセス起動後に GOT エントリを書き換えると `SIGSEGV` が発生します

## 決定事項

追加の設定変更は不要です。Rust のデフォルトビルド設定で Full RELRO が有効であり、GOT 上書きによるバイパスは防御されています。
