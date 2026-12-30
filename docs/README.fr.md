# waterfill

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![crates.io downloads](https://img.shields.io/crates/d/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![docs.rs](https://img.shields.io/docsrs/waterfill?style=social&logo=docsdotrs)](https://docs.rs/waterfill)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/waterfill/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/waterfill/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25807187-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25807187)

Répartit équitablement une ressource limitée : personne ne reçoit plus que ce qu'il demande, et
ce qui reste va aux autres.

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

Il sert pour la bande passante, la mémoire entre des caches, les processeurs, les connexions à
une base de données entre des services, les colonnes d'un tableau ou le quota de chaque client.

Les solutions faciles ne sont pas équitables. Si chacun reçoit la même part, ce que l'un
n'utilise pas est perdu : dans le premier exemple, 23 sur 100. Si la part est proportionnelle à
la demande, c'est celui qui exagère qui gagne. Et si chaque part est arrondie à la fin, leur
somme ne donne pas le total.

## Utilisation

```sh
cargo add waterfill
```

- `split(capacity, wants)` est destiné aux nombres entiers. `split_in_place` n'a pas besoin de
  mémoire supplémentaire.
- `split_with` gère aussi des poids, et des garanties avec `at_least`. Il renvoie une erreur s'il
  n'y a pas assez pour les honorer.
- `Network` est destiné à plusieurs ressources à la fois : les liens d'un réseau, ou le
  processeur et la mémoire d'un serveur. Chaque flux prend la même quantité sur toutes celles
  qu'il utilise.

Les unités qui ne peuvent pas être divisées vont à ceux qui perdent la plus grande fraction, et,
à égalité, aux premiers de la liste. Le résultat est donc toujours le même, et la somme tombe
toujours juste.

Il ne dépend ni d'autres crates ni de la bibliothèque standard, seulement de `alloc`.

## Article

Les démonstrations de la façon dont `split_with` arrondit quand les unités ne se divisent pas,
de ce que cela optimise et de ce que cela n'optimise pas, se trouvent dans une prépublication
de
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082) : ["Weighted Max-Min Fairness in Whole Units: Criteria, Rounding and Exact Computation"](https://doi.org/10.5281/zenodo.25807187), 2026 (en anglais).

Pour citer l'article ou ce crate, utilisez [CITATION.cff](../CITATION.cff).

## Avant de l'utiliser

- Équitable signifie ici max-min : personne ne peut recevoir davantage sans le prendre à un autre
  qui a autant ou moins. Il existe d'autres approches, comme par les prix, ou celle qui minimise
  la perte totale.
- C'est exact avec des nombres réels, et à une unité près avec des entiers : avec les poids 1
  et 2 et une seule unité, `split_with` donne 0 et 1. Avec des poids, ce qui compte est ce que
  chacun a, divisé par son poids.
- Il répartit une seule fois. Si les demandes changent, appelez-le de nouveau. Il n'ordonne rien
  dans le temps, comme le fait un ordonnanceur.
- Avec des poids différents, une unité de capacité en plus peut faire passer une unité de l'un à
  l'autre.
- `Network` utilise des nombres à virgule, un lien peut donc dépasser sa capacité dans les
  derniers chiffres.
- Le « water-filling » de la capacité des canaux, en théorie de l'information, est un autre
  problème. Voyez [`channel-capacity`](https://crates.io/crates/channel-capacity).

## Comment il est testé

- `split` face à la distribution des unités une par une, et `split_with` face à des fractions
  exactes en Python : 30 000 cas avec des nombres allant jusqu'au plus grand `u64`, et tous
  étaient égaux.
- `Network` face à des programmes linéaires répétés dans SciPy : 1 500 cas, avec un écart de 5
  sur 10⁸ au plus. Certains figurent dans les tests.
- Sur des cas aléatoires, on vérifie que le résultat respecte la définition de l'équité.

## Vitesse

Face à la version habituelle, qui trie les demandes, sur un serveur à 4 cœurs :

| | `split` | avec tri |
|---|---|---|
| 10 | 0,10 µs | 0,14 µs |
| 1 000 | 5,8 µs | 25 µs |
| 1 000 000 | 13 ms | 93 ms |

`split_with`, lui, trie, et a pris 65 µs avec 1 000. Un réseau de 1 000 liens et 100 000 flux a
pris 28 ms.

## Version minimale de Rust prise en charge

Rust 1.88. Le crate n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/waterfill/discussions) pour
vos questions.

## Licence

[waterfill](https://github.com/fernandodilland/waterfill) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
