# waterfill

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![crates.io downloads](https://img.shields.io/crates/d/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![docs.rs](https://img.shields.io/docsrs/waterfill?style=social&logo=docsdotrs)](https://docs.rs/waterfill)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/waterfill/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/waterfill/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25807187-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25807187)

Reparte un recurso limitado de forma justa: nadie recibe más de lo que quiere, y lo que sobra
es para los demás.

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

Sirve para ancho de banda, memoria entre cachés, procesadores, conexiones a una base de datos
entre servicios, las columnas de una tabla o el cupo de cada cliente.

Las formas fáciles no son justas. Si a cada quien le toca lo mismo, lo que alguien no usa se
pierde: en el primer ejemplo, 23 de 100. Si es en proporción a lo que piden, gana quien exagera. Y
si cada parte se redondea al final, no suman el total.

## Uso

```sh
cargo add waterfill
```

- `split(capacidad, pedidos)` es para números enteros. `split_in_place` no necesita más memoria.
- `split_with` también tiene pesos, y promesas con `at_least`. Devuelve un error si no alcanza
  para ellas.
- `Network` es para varios recursos a la vez: los enlaces de una red, o el procesador y la memoria
  de un servidor. Cada flujo toma lo mismo de todos los que usa.

Las unidades que no se pueden dividir son para quienes pierden la mayor fracción, y para los
primeros de la lista si es igual. Así el resultado es siempre el mismo, y siempre suma.

No depende de otras crates ni de la biblioteca estándar, solo de `alloc`.

## Artículo

Las demostraciones de cómo redondea `split_with` cuando las unidades no se pueden dividir, y de
qué optimiza eso y qué no, están en un preprint de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Weighted Max-Min Fairness in Whole Units: Criteria, Rounding and Exact Computation"](https://doi.org/10.5281/zenodo.25807187), 2026 (en inglés).

Para citar el artículo o esta librería, usa [CITATION.cff](../CITATION.cff).

## Antes de usarla

- Justo quiere decir aquí max-min: nadie puede recibir más sin quitarle a otro que tiene lo mismo o
  menos. Hay otras formas, como por precio, o la que pierde menos en total.
- Eso es exacto con números reales, y con enteros puede variar en una unidad: con pesos 1 y 2 y
  una sola unidad, `split_with` da 0 y 1. Con pesos, cuenta lo que tiene cada quien dividido
  entre su peso.
- Reparte una vez. Si cambia lo que quieren, llámala otra vez. No ordena nada en el tiempo, como
  hace un planificador.
- Con pesos distintos, una unidad más de capacidad puede mover una unidad de uno a otro.
- `Network` usa números con decimales, así que un enlace puede pasarse de su capacidad en las
  últimas cifras.
- El «water-filling» de la capacidad de canales, de la teoría de la información, es otro problema.
  Mira [`channel-capacity`](https://crates.io/crates/channel-capacity).

## Cómo se prueba

- `split` contra dar las unidades una por una, y `split_with` contra fracciones exactas en Python:
  30,000 casos con números hasta el mayor `u64`, y todos fueron iguales.
- `Network` contra programas lineales repetidos en SciPy: 1,500 casos, con una diferencia de 5 en 10⁸
  como máximo. Algunos están en las pruebas.
- Con casos al azar, que el resultado cumpla la definición de justo.

## Velocidad

Contra la versión de siempre, que ordena los pedidos, en un servidor de 4 núcleos:

| | `split` | ordenar |
|---|---|---|
| 10 | 0.10 µs | 0.14 µs |
| 1,000 | 5.8 µs | 25 µs |
| 1,000,000 | 13 ms | 93 ms |

`split_with` sí ordena, y tomó 65 µs con 1,000. Una red con 1,000 enlaces y 100,000 flujos tomó 28 ms.

## Versión mínima de Rust

Rust 1.88. No depende de ninguna otra.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/waterfill/discussions) para las preguntas.

## Licencia

[waterfill](https://github.com/fernandodilland/waterfill) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
