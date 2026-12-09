# katana-render-plantuml

独立移植候補の PlantUML renderer PoC です。由来は KRR v0.4.26、commit
`e48463b05508d2562193407d2147633b5e546f5c` です。PlantUML の JNI/JVM 呼出し、
JAR の取得・SHA-256 検証、環境変数による JAR/JVM/cache 解決、SVG 出力、公開
renderer API、テーマ、公式・代表 fixture を候補内に保持します。

## 構成と境界

- `src/markdown/plantuml_renderer/`: 既存の JAR asset、runtime path、JNI bridge、
  PlantUML theme とエラー処理。
- `src/renderer/`: `RenderInput`/`RenderOutput` と PlantUML renderer の接続。
- `tests/fixtures/plantuml/`: 元 KRR の PlantUML fixture。ローカル JAR/JVM がある場合
  に JNI 実描画を検査します。
- `vendor/plantuml/1.2026.10/plantuml.jar.sha256`: 元 manifest の固定 checksum。
  JAR 本体は候補へ同梱せず、既存の cache/download 検証契約を使います。
- `scripts/plantuml/`: KRR由来の公式JVM描画、参照画像比較、SHA-256とキャッシュの入口。
- `tests/fixtures/plantuml/official/official-dark/`: KRRに登録済みの参照画像9枚。
- `tests/fixtures/plantuml/official/official-dark-v1.2026.10/`: 固定JAR 1.2026.10で
  公式CLIから生成した参照画像9枚と、入力・ツール・画像の由来を示す `provenance.json`。
- `scripts/plantuml/fixture-render.ts`: PlantUML fixtureを列挙し、外部renderer CLIの
  `plantuml render --input ... --output ...` 契約へ渡す候補専用wrapperです。既定renderer
  は `krr`、`KRR_PLANTUML_RENDERER` または `--renderer` で所有repoの独立rendererを指定します。
- `src/bin/plantuml.rs`: 候補libを直接呼ぶ独立CLI入口です。現行KRR CLIと同じ
  `plantuml render` の入力/出力、JAR/cache選択、theme、raw fallback、warning/error終了を
  候補側で保持します。

### 採点

公式入力と公式・候補PNGのファイル名を全件照合し、共通検証の画像正規化、
4指標、最小値、レポートを使います。既定閾値は100です。現行JARの公式CLIと
候補CLIを同じJAR、Java、Chromiumの条件で実行し、9件すべてが100点で一致しました。
KRRに登録済みの画像との比較では最低81.40点を記録し、公式CLIと既存画像の比較でも
同じ差を確認しました。

PlantUML所有のCIで正式採点を実行します。KRRは採用版の証跡と、MermaidとPlantUMLを
組み合わせる既存の統合検査を担当します。

## 検査入口

候補ディレクトリで `cargo test --lib` と `cargo test --test plantuml_renderer`
を実行します。欠落・不正JARの処理、公開API、テーマ、JNIによるSVG生成を検査します。
macOS arm64で単体64件、結合17件が成功しています。
