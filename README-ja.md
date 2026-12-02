# neco-funcgraph

[English](README.md)

## 概要

neco-funcgraph は、型付きの関数定義、個々の関数適用、パラメータ束縛、版付きの有限な関数グラフのデータ型と構造検証を提供するクレートです。識別子、版、領域、本体、原始関数は内容を解釈しない文字列で、領域は完全一致で比較します。このクレートはグラフ構造の検証だけを担い、関数の実行、パラメータ値の保存、描画、永続化は利用側が行います。

外部依存なしで動作し、既定の feature を無効にすると `alloc` を用いた `no_std` 環境でビルドできます。

- `std` ( 既定で有効 ) : 失敗型に `std::error::Error` を実装する
- `--no-default-features`: `no_std` としてビルドする

## 使い方

```rust
use neco_funcgraph::{
    construct_graph, Application, ApplicationIdentity, FunctionDefinition, FunctionIdentity,
    GraphDeclaration, GraphRevision, Product, ProductIdentity, Provenance, QualifiedRevision,
};

fn main() -> Result<(), neco_funcgraph::GraphConstructionFailure> {
    let provenance = Provenance::new("example".into(), "v1".into(), "constant".into());
    let function = QualifiedRevision::<FunctionIdentity, GraphRevision>::new(
        FunctionIdentity::new("source".into()), GraphRevision::new("v1".into()),
    );
    let definition = FunctionDefinition::primitive(
        function.clone(), vec![], vec![],
        Product::function_result(
            ProductIdentity::new("source-result".into()),
            FunctionIdentity::new("source".into()), "number".into(), provenance.clone(),
        ),
        "constant".into(), provenance.clone(),
    );
    let application = Application::new(
        ApplicationIdentity::new("first".into()), function, vec![], vec![],
        Product::application_result(
            ProductIdentity::new("first-result".into()),
            ApplicationIdentity::new("first".into()), "number".into(), provenance.clone(),
        ),
        provenance,
    );
    let graph = construct_graph(GraphDeclaration::new(
        GraphRevision::new("graph-v1".into()), vec![definition], vec![application], vec![], vec![],
    ))?;
    assert_eq!(graph.applications().len(), 1);
    Ok(())
}
```

## 公開 API

| 項目 | 説明 |
|------|------|
| `FunctionDefinition` | 版を持つ関数定義。引数とパラメータの要求、結果の `Product`、本体または原始関数の識別子を持つ |
| `Application` | 関数の版に対する個々の適用。引数の接続とパラメータの割り当てを持つ |
| `Product` | 領域ラベルを持つ、ソース・関数の結果・適用の結果のいずれか |
| `Requirement`, `Connection` | 関数が持つ引数の要求と、有向の引数接続 |
| `ParameterBinding` | 関数が持つ共有のパラメータ束縛、または適用が持つ複製のパラメータ束縛 |
| `GraphDeclaration` | 各要素一覧の順序が決定的に定まる有限グラフ |
| `ApplicationDeclaration`, `ParameterBindingDeclaration` | 元のグラフの版と結果のグラフの版を示す要求 |
| `construct_graph` | 完全なグラフを検証し、その宣言を返す |
| `apply_function` | 適用を追加し、結果の途中段階のグラフを検証する |
| `bind_parameter` | 束縛を追加し、結果の途中段階のグラフを検証する |
| 識別子の型 | 内容を解釈しない型付き識別子 |
| `GraphRevision`, `ParameterStoreRevision` | 内容を解釈しないグラフの版とパラメータストアの版 |
| `QualifiedRevision`, `LearningStateRevision` | 識別子付きの版、およびグラフの版とパラメータストアの版の組 |
| `Provenance` | 由来元の識別子、由来元の版、導出 |
| `GraphFailure` | 操作、オペランドの由来、違反した条件、省略可能な証拠、寄与した失敗 |
| `GraphConstructionFailure` | `construct_graph` の失敗ラッパー |
| `ApplicationFailure` | `apply_function` の失敗ラッパー |
| `ParameterBindingFailure` | `bind_parameter` の失敗ラッパー |

各ラッパーからは、元の失敗を `graph_failure()` と `into_graph_failure()` で取り出せます。

検証では、識別子の重複、所有関係の矛盾、関数定義の未解決または版の不一致、引数の接続やパラメータ割り当ての不足・不一致、領域の不一致、未解決の束縛、適用の依存関係の循環がある場合に失敗を返します。引数の供給元には、ソースの `Product` と適用の結果だけを使えます。

適用または束縛を追加する操作では、要求の元の版が入力グラフの版に等しく、結果の版が元の版と異なる必要があります。返されるのは途中段階のグラフで、未参照の共有束縛と、将来の所有者とパラメータが一意に定まる未解決の束縛参照を受理します。完全なグラフとして使う前に、`construct_graph` で検証してください。

## 版の発行用モジュール

非表示のモジュール `__private` は、関数グラフの版を発行するクレート専用の内部モジュールであり、関数グラフ利用者向け API の対象外です。シグネチャはリリースごとに変わり得ます。

- `qualified_revision_from_parts`: 呼び出し側が渡す識別子と版の型から `QualifiedRevision` を構築する
- `mismatch_witness`: 期待する文字列と実際の文字列を、バイト長付きで符号化する
- `validate_partial_graph`: 途中段階のグラフを検証する

## ライセンス

MIT
