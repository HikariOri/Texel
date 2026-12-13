# ドキュメント案内

[简体中文](README.md) · [English](README.en.md) · **日本語**

- [ユーザーマニュアル](manual/ja/README.md) · [設定](manual/ja/02-project.md) · [コマンド](manual/ja/06-cli.md) · [オフラインの数式表示](manual/ja/07-output-themes.md)
- [サンプルと前提条件](../examples/README.ja.md) · [プロジェクトの概要](../README.ja.md)

## 開発者向け資料

`cargo doc --workspace --no-deps --locked --offline` で [Rust API ドキュメント](design/TESTING.md#m19-rustdoc)を生成します。`target/doc/texel_compiler/index.html` を開き、まず `Compiler::run` の実例をご覧ください。

設計資料は中国語です。記載が異なる場合は言語、設定、IR の仕様書を優先します。

- [仕様書](spec) · [設計](design) · [ロードマップ](design/ROADMAP.md) · [バックログ](design/BACKLOG.md)
- [設計判断の記録](adr) · [検証結果とライセンス調査](milestones) · [ロゴ](assets)
