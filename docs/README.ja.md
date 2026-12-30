# waterfill

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![crates.io downloads](https://img.shields.io/crates/d/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![docs.rs](https://img.shields.io/docsrs/waterfill?style=social&logo=docsdotrs)](https://docs.rs/waterfill)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/waterfill/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/waterfill/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25807187-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25807187)

限られた資源を公平に分配します。誰も希望する量より多くは受け取らず、余った分はほかの人に回ります。

```rust
use waterfill::{Network, Want, split, split_with};

// They want 10, 50 and 80, and there are 100.
assert_eq!(split(100, &[10, 50, 80]), [10, 45, 45]);

// The first one always needs 8, and the second one paid for twice as much.
let wants = [Want::up_to(10).at_least(8), Want::any().weight(2), Want::any()];
assert_eq!(split_with(20, &wants)?, [8, 8, 4]);

// Two links, and what goes through each one, or through both.
let mut network = Network::new(&[100.0, 30.0]);
network.flow(&[0]);
network.flow(&[0, 1]);
network.flow(&[1]).up_to(5.0);
assert_eq!(network.solve()?, [75.0, 25.0, 5.0]);
```

帯域幅、キャッシュ間のメモリ、プロセッサー、サービス間のデータベース接続、表の列幅、クライアントごとの割り当てなどに使えます。

簡単な方法は公平ではありません。全員に同じ量を割り当てると、誰かが使わない分は無駄になります。最初の例では、100 のうち 23 です。希望量に比例して割り当てると、多めに申告した人が得をします。また、最後にそれぞれの取り分を丸めると、合計が合わなくなります。

## 使い方

```sh
cargo add waterfill
```

- `split(capacity, wants)` は整数用です。`split_in_place` は追加のメモリを必要としません。
- `split_with` は、重みと、`at_least` による最低保証も扱います。保証分を満たすには足りない場合は、エラーを返します。
- `Network` は、ネットワークのリンクや、サーバーのプロセッサーとメモリのように、複数の資源を同時に分配するためのものです。各フローは、使うすべての資源から同じ量を取ります。

分割できない単位は、切り捨てられる端数が最も大きい相手に渡し、端数が同じ場合は一覧の先頭側から渡します。そのため、結果は常に同じで、合計も必ず一致します。

ほかのクレートにも標準ライブラリにも依存せず、必要なのは `alloc` だけです。

## 論文

単位を分割できないときに `split_with` がどのように丸めるか、それが何を最適化し、何を最適化しないかの証明は、[Fernando Dilland](https://orcid.org/0009-0009-4639-2082) のプレプリント ["Weighted Max-Min Fairness in Whole Units: Criteria, Rounding and Exact Computation"](https://doi.org/10.5281/zenodo.25807187)（2026 年、英語）にまとめてあります。

論文またはこのクレートを引用するときは、[CITATION.cff](../CITATION.cff) を使ってください。

## 使う前に

- ここでいう公平とは、max-min 公平のことです。取り分が自分と同じか少ない相手から奪わない限り、誰も取り分を増やせません。価格に基づく方法や、全体の損失を最小にする方法など、ほかの考え方もあります。
- これは実数では厳密に成り立ち、整数では一単位までのずれがあります。重みが 1 と 2 で一単位だけを分けると、`split_with` の結果は 0 と 1 です。重みがある場合は、それぞれの取り分を重みで割った値で比べます。
- 分配は一回限りです。希望量が変わった場合は、もう一度呼び出してください。スケジューラーのように、時間軸上で順序を決めることはしません。
- 重みが異なる場合、容量が一単位増えると、ある相手から別の相手へ一単位が移ることがあります。
- `Network` は小数を使うため、リンクが末尾の桁で容量を超えることがあります。
- 情報理論における通信路容量の注水定理（water-filling）は、別の問題です。そちらは [`channel-capacity`](https://crates.io/crates/channel-capacity) をご覧ください。

## テスト方法

- `split` は単位を一つずつ配る方法と、`split_with` は Python の厳密な分数計算と比較しています。最大の `u64` までの数値を使った 30,000 件は、すべて一致しました。
- `Network` は、SciPy で線形計画問題を繰り返し解いた結果と比較しています。1,500 件で、差は最大でも 10⁸ 分の 5 です。その一部はテストに含まれています。
- 無作為なケースで、結果が公平の定義を満たすことを確かめています。

## パフォーマンス

希望量をソートする一般的な実装と、4 コアのサーバーで比較した結果です。

| | `split` | ソート |
|---|---|---|
| 10 | 0.10 µs | 0.14 µs |
| 1,000 | 5.8 µs | 25 µs |
| 1,000,000 | 13 ms | 93 ms |

`split_with` はソートを行い、1,000 件で 65 µs かかりました。1,000 本のリンクと 100,000 本のフローを持つネットワークでは、28 ms かかりました。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/waterfill/discussions) をご利用ください。

## ライセンス

[waterfill](https://github.com/fernandodilland/waterfill) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
