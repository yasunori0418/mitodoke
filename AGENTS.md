# AGENTS.md

mitodoke は、ソフトウェア開発における品質に関する判断の成果物を構造化し、上流の変更で再確認が要る下流の成果物を検出して、人間が品質に責任を持つことを支える品質支援プラットフォーム。製品の考え方は解決策（[docs/solution/index.md](docs/solution/index.md)）、現状は [README.ja.md](README.ja.md)。

## コメントと文字列の規約

コードのコメントと利用者向け文字列は、次の 5 項目に従う。

- 連続するコメント行の散文は 3 行以内にする。箇条書きも散文に数える
- 現時点の動作と決定だけを書く。過去の経緯（以前はこうだった、なぜ変えたか）と、ADR・Issue・PR への参照は書かない。経緯は commit と ADR に残す
- 利用者向け文字列（ヘルプ・エラーメッセージなど）に ADR 番号を出さない
- コメントにコードブロックを残してよいのは、判定表・利用者向けのサンプル・実行例だけとする
- `panic!`・`unreachable!`・`expect`・`assert!` 系の文と、lint の属性の `reason` は英語で書く。fixture とテストの入力の値は対象にしない

## sara の版

`.tack/pins.lock.json` の更新で devShell の sara の CLI の版が上がったら、同じ pull request で sara-core を同じ版に上げる。

- 更新の前後で `nix develop '.?dir=dev#sara' -c sara --version` を比べ、上がったかを確かめる
- `Cargo.toml` の `sara-core = "=<版>"` を直し、`cargo update -p sara-core --precise <版>` で `Cargo.lock` を揃える
- infrastructure `build-verification-and-release` の表にある版の行を直す
- 揃えられないときは、sara の CLI が上がる input の更新を見送る

規範は [docs/quality/sara-version-upgrade-policy.md](docs/quality/sara-version-upgrade-policy.md)。

## Agent skills

### Issue tracker

Issue は GitHub Issues で管理し、`gh` コマンドで操作する。tracking・epic・sub-issue・defect の運用は
`docs/agents/issue-tracker.md`。

### Triage labels

トリアージのラベルは `needs-triage` / `needs-info` / `ready-for-agent` / `ready-for-human` / `wontfix` の 5 つ。
意味と、構造ラベル（`tracking` / `epic` / `task`）・種別のラベル（`bug` / `documentation` /
`enhancement`）・欠陥の分類のラベル（`risk-expected` / `risk-unexpected`）は `docs/agents/triage-labels.md` が持つ。
