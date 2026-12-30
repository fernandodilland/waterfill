# waterfill

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![crates.io downloads](https://img.shields.io/crates/d/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![docs.rs](https://img.shields.io/docsrs/waterfill?style=social&logo=docsdotrs)](https://docs.rs/waterfill)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/waterfill/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/waterfill/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25807187-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25807187)

公平地分配有限的资源：没有人得到超过自己想要的量，剩下的部分分给其他人。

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

它适用于带宽、多个缓存之间的内存、处理器、多个服务之间的数据库连接、表格的列宽，或每个客户端的配额。

简单的做法并不公平。如果每人分到相同的份额，某人用不完的部分就浪费了：在第一个示例中，100 里浪费了 23。如果按申请量成比例分配，夸大需求的人就占便宜。而如果最后把每一份分别取整，它们加起来又不等于总量。

## 用法

```sh
cargo add waterfill
```

- `split(capacity, wants)` 用于整数。`split_in_place` 不需要额外内存。
- `split_with` 还支持权重，并可用 `at_least` 设置保底量。如果总量不够满足这些保底量，它会返回错误。
- `Network` 用于同时分配多种资源：网络中的各条链路，或服务器的处理器和内存。每个流从它使用的所有资源中占用相同的量。

无法再分的单位分给被舍去的小数部分最大的一方；如果相同，则分给列表中靠前的一方。因此结果总是一样的，而且总能加得起来。

它不依赖其他 crate，也不依赖标准库，只依赖 `alloc`。

## 论文

当单位不可分割时 `split_with` 如何取整，以及这样做优化了什么、没有优化什么，其证明见 [Fernando Dilland](https://orcid.org/0009-0009-4639-2082) 的预印本 ["Weighted Max-Min Fairness in Whole Units: Criteria, Rounding and Exact Computation"](https://doi.org/10.5281/zenodo.25807187)（2026 年，英文）。

引用论文或这个 crate 时，请使用 [CITATION.cff](../CITATION.cff)。

## 使用之前

- 这里的公平指最大最小公平（max-min）：任何人要多得，都只能从份额相同或更少的另一方那里拿。还有其他方式，例如按价格分配，或使总损失最小。
- 对实数而言这是精确的，对整数则可能有一个单位的偏差：权重为 1 和 2、只有一个单位时，`split_with` 的结果是 0 和 1。有权重时，比较的是每一方所得除以其权重的值。
- 它只做一次分配。如果各方的需求变了，请再次调用。它不会像调度器那样在时间上安排先后顺序。
- 在权重不同时，总量增加一个单位，可能会使另一个单位从一方转到另一方。
- `Network` 使用浮点数，因此某条链路的占用可能在末位数字上超出其容量。
- 信息论中针对信道容量的注水算法（water-filling）是另一个问题。参见 [`channel-capacity`](https://crates.io/crates/channel-capacity)。

## 它是如何测试的

- `split` 与逐个单位分发的做法对比，`split_with` 与 Python 中的精确分数计算对比：30,000 个用例，数值最大到 `u64` 的上限，结果全部相同。
- `Network` 与在 SciPy 中反复求解线性规划的结果对比：1,500 个用例，最大差异为 10⁸ 分之 5。其中一些用例已收录在测试中。
- 用随机用例检查结果是否符合公平的定义。

## 性能

与先对需求排序的常规实现对比，在一台 4 核服务器上：

| | `split` | 排序 |
|---|---|---|
| 10 | 0.10 µs | 0.14 µs |
| 1,000 | 5.8 µs | 25 µs |
| 1,000,000 | 13 ms | 93 ms |

`split_with` 则需要排序，处理 1,000 项耗时 65 µs。一个包含 1,000 条链路和 100,000 个流的网络耗时 28 ms。

## 最低支持的 Rust 版本

Rust 1.88。本 crate 没有任何依赖。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/waterfill/discussions) 提问。

## 许可证

[waterfill](https://github.com/fernandodilland/waterfill) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
