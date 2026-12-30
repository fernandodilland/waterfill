# waterfill

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![crates.io downloads](https://img.shields.io/crates/d/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![docs.rs](https://img.shields.io/docsrs/waterfill?style=social&logo=docsdotrs)](https://docs.rs/waterfill)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/waterfill/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/waterfill/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25807187-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25807187)

Divides a limited resource fairly: nobody gets more than what they want, and what is left goes to
the others.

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

It is for bandwidth, memory between caches, processors, database connections between services,
the columns of a table, or the quota of each client.

The easy ways are not fair. If each one gets the same part, what someone does not use is lost: in
the first example, 23 of 100. If it is in proportion to what they ask for, the one that
exaggerates wins. And if each part is rounded at the end, they do not add up to the total.

## Usage

```sh
cargo add waterfill
```

- `split(capacity, wants)` is for whole numbers. `split_in_place` does not need more memory.
- `split_with` also has weights, and promises with `at_least`. It returns an error if there is not
  enough for them.
- `Network` is for several resources at the same time: the links of a network, or the processor and
  the memory of a server. Each flow takes the same from all the ones that it uses.

The units that cannot be divided go to the ones that lose the largest fraction, and to the first
ones in the list if it is the same. So the result is always the same, and it always adds up.

It does not depend on other crates or on the standard library, only on `alloc`.

## Paper

The proofs of how `split_with` rounds when the units cannot be divided, and of what that
optimises and what it does not, are in a preprint by
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Weighted Max-Min Fairness in Whole Units: Criteria, Rounding and Exact Computation"](https://doi.org/10.5281/zenodo.25807187), 2026.

To cite the paper or this crate, use [CITATION.cff](CITATION.cff).

## Before you use it

- Fair is max-min here: nobody can get more without taking it from another one that has the same
  or less. There are other ways, such as by price, or losing the least in total.
- That is exact with real numbers, and up to one unit with whole ones: with weights 1 and 2 and
  a single unit, `split_with` gives 0 and 1. With weights, what counts is what each one has
  divided by its weight.
- It divides once. If what they want changes, call it again. It does not put anything in order in
  time, as a scheduler does.
- With different weights, one more unit of capacity can move a unit from one to another.
- `Network` uses decimal numbers, so a link can be over its capacity in the last digits.
- The water-filling of the capacity of channels, of information theory, is another problem. See
  [`channel-capacity`](https://crates.io/crates/channel-capacity).

## How it is tested

- `split` against giving the units one by one, and `split_with` against exact fractions in Python:
  30,000 cases with numbers up to the largest `u64`, and all of them were equal.
- `Network` against repeated linear programs in SciPy: 1,500 cases, with a difference of 5 in 10⁸ at
  most. Some of them are in the tests.
- With random cases, that the result is the definition of fair.

## Performance

Against the usual version, which sorts what they want, on a server with 4 cores:

| | `split` | sorting |
|---|---|---|
| 10 | 0.10 µs | 0.14 µs |
| 1,000 | 5.8 µs | 25 µs |
| 1,000,000 | 13 ms | 93 ms |

`split_with` does sort, and took 65 µs with 1,000. A network with 1,000 links and 100,000 flows took
28 ms.

## Minimum supported Rust version

Rust 1.88. The crate does not depend on any other.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/waterfill/discussions) for questions.

## License

[waterfill](https://github.com/fernandodilland/waterfill) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
