# waterfill

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![crates.io downloads](https://img.shields.io/crates/d/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![docs.rs](https://img.shields.io/docsrs/waterfill?style=social&logo=docsdotrs)](https://docs.rs/waterfill)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/waterfill/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/waterfill/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25807187-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25807187)

Divide um recurso limitado de forma justa: ninguém recebe mais do que quer, e o que sobra vai
para os outros.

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

Serve para largura de banda, memória entre caches, processadores, conexões de banco de dados
entre serviços, as colunas de uma tabela ou a cota de cada cliente.

As formas fáceis não são justas. Se cada um recebe a mesma parte, o que alguém não usa se
perde: no primeiro exemplo, 23 de 100. Se é em proporção ao que pedem, quem exagera ganha. E,
se cada parte é arredondada no final, elas não somam o total.

## Uso

```sh
cargo add waterfill
```

- `split(capacity, wants)` é para números inteiros. `split_in_place` não precisa de mais
  memória.
- `split_with` também tem pesos, e promessas com `at_least`. Ele devolve um erro se não há o
  suficiente para elas.
- `Network` é para vários recursos ao mesmo tempo: os enlaces de uma rede, ou o processador e a
  memória de um servidor. Cada fluxo toma o mesmo de todos os que usa.

As unidades que não podem ser divididas vão para os que perdem a maior fração e, em caso de
empate, para os primeiros da lista. Assim o resultado é sempre o mesmo, e a soma sempre bate.

Ele não depende de outros crates nem da biblioteca padrão, apenas de `alloc`.

## Artigo

As demonstrações de como `split_with` arredonda quando as unidades não podem ser divididas, e
do que isso otimiza e do que não otimiza, estão em um preprint de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Weighted Max-Min Fairness in Whole Units: Criteria, Rounding and Exact Computation"](https://doi.org/10.5281/zenodo.25807187), 2026 (em inglês).

Para citar o artigo ou este crate, use [CITATION.cff](../CITATION.cff).

## Antes de usar

- Justo aqui é max-min: ninguém pode receber mais sem tirar de outro que tem o mesmo ou menos.
  Há outras formas, como por preço, ou a que perde menos no total.
- Isso é exato com números reais, e com inteiros pode variar em uma unidade: com pesos 1 e 2 e
  uma única unidade, `split_with` dá 0 e 1. Com pesos, conta o que cada um tem dividido pelo
  seu peso.
- Ele divide uma vez. Se o que querem muda, chame de novo. Ele não ordena nada no tempo, como
  faz um escalonador.
- Com pesos diferentes, uma unidade a mais de capacidade pode passar uma unidade de um para
  outro.
- `Network` usa números decimais, então um enlace pode passar da sua capacidade nos últimos
  dígitos.
- O water-filling da capacidade de canais, da teoria da informação, é outro problema. Veja o
  [`channel-capacity`](https://crates.io/crates/channel-capacity).

## Como é testado

- `split` contra a entrega das unidades uma a uma, e `split_with` contra frações exatas em
  Python: 30.000 casos com números até o maior `u64`, e todos foram iguais.
- `Network` contra programas lineares repetidos no SciPy: 1.500 casos, com uma diferença de 5
  em 10⁸ no máximo. Alguns deles estão nos testes.
- Com casos aleatórios, que o resultado atende à definição de justo.

## Velocidade

Contra a versão habitual, que ordena os pedidos, em um servidor com 4 núcleos:

| | `split` | ordenando |
|---|---|---|
| 10 | 0,10 µs | 0,14 µs |
| 1.000 | 5,8 µs | 25 µs |
| 1.000.000 | 13 ms | 93 ms |

`split_with` de fato ordena, e levou 65 µs com 1.000. Uma rede com 1.000 enlaces e 100.000
fluxos levou 28 ms.

## Versão mínima de Rust suportada

Rust 1.88. O crate não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/waterfill/discussions) para
perguntas.

## Licença

O [waterfill](https://github.com/fernandodilland/waterfill) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
