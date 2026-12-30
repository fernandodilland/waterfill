# waterfill

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![crates.io downloads](https://img.shields.io/crates/d/waterfill?style=social&logo=rust)](https://crates.io/crates/waterfill)
[![docs.rs](https://img.shields.io/docsrs/waterfill?style=social&logo=docsdotrs)](https://docs.rs/waterfill)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/waterfill/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/waterfill/actions/workflows/ci.yml)
[![Paper](https://img.shields.io/badge/paper-10.5281%2Fzenodo.25807187-blue?style=social&logo=doi)](https://doi.org/10.5281/zenodo.25807187)

Teilt eine begrenzte Ressource fair auf: Niemand bekommt mehr, als er will, und was übrig
bleibt, geht an die anderen.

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

Es ist für Bandbreite, Speicher zwischen Caches, Prozessoren, Datenbankverbindungen zwischen
Diensten, die Spalten einer Tabelle oder das Kontingent jedes Kunden.

Die einfachen Wege sind nicht fair. Bekommt jeder gleich viel, geht verloren, was jemand nicht
nutzt: im ersten Beispiel 23 von 100. Wird im Verhältnis zum Verlangten verteilt, gewinnt, wer
übertreibt. Und wenn am Ende jeder Anteil gerundet wird, ergeben sie nicht die Gesamtmenge.

## Verwendung

```sh
cargo add waterfill
```

- `split(capacity, wants)` ist für ganze Zahlen. `split_in_place` braucht keinen zusätzlichen
  Speicher.
- `split_with` hat außerdem Gewichte und gibt Zusagen mit `at_least`. Es gibt einen Fehler
  zurück, wenn es für diese nicht reicht.
- `Network` ist für mehrere Ressourcen gleichzeitig: die Verbindungen eines Netzwerks oder
  Prozessor und Arbeitsspeicher eines Servers. Jeder Fluss nimmt von allen, die er nutzt,
  gleich viel.

Die Einheiten, die sich nicht teilen lassen, gehen an diejenigen, die den größten Bruchteil
verlieren, und bei Gleichstand an die ersten in der Liste. So ist das Ergebnis immer dasselbe,
und die Summe geht immer auf.

Es hängt weder von anderen Crates noch von der Standardbibliothek ab, nur von `alloc`.

## Artikel

Die Beweise dafür, wie `split_with` rundet, wenn sich die Einheiten nicht teilen lassen, was
das optimiert und was nicht, stehen in einem Preprint von
[Fernando Dilland](https://orcid.org/0009-0009-4639-2082): ["Weighted Max-Min Fairness in Whole Units: Criteria, Rounding and Exact Computation"](https://doi.org/10.5281/zenodo.25807187), 2026 (auf Englisch).

Um den Artikel oder dieses Crate zu zitieren, verwende [CITATION.cff](../CITATION.cff).

## Bevor du es verwendest

- Fair heißt hier max-min: Niemand kann mehr bekommen, ohne es jemandem wegzunehmen, der gleich
  viel oder weniger hat. Es gibt andere Wege, etwa über den Preis oder mit dem insgesamt
  geringsten Verlust.
- Das gilt genau für reelle Zahlen und bis auf eine Einheit für ganze: Mit den Gewichten 1 und
  2 und einer einzigen Einheit ergibt `split_with` 0 und 1. Mit Gewichten zählt, was jeder hat,
  geteilt durch sein Gewicht.
- Es teilt einmal auf. Wenn sich die Wünsche ändern, ruf es erneut auf. Es bringt nichts in
  eine zeitliche Reihenfolge, wie es ein Scheduler tut.
- Bei unterschiedlichen Gewichten kann eine zusätzliche Einheit Kapazität eine Einheit von
  einem zum anderen verschieben.
- `Network` verwendet Dezimalzahlen, daher kann eine Verbindung in den letzten Stellen über
  ihrer Kapazität liegen.
- Das Water-Filling der Kanalkapazität aus der Informationstheorie ist ein anderes Problem.
  Siehe [`channel-capacity`](https://crates.io/crates/channel-capacity).

## Wie es getestet wird

- `split` gegen das Verteilen der Einheiten eine nach der anderen und `split_with` gegen exakte
  Brüche in Python: 30.000 Fälle mit Zahlen bis zum größten `u64`, und alle waren gleich.
- `Network` gegen wiederholte lineare Programme in SciPy: 1.500 Fälle, mit einer Abweichung von
  höchstens 5 in 10⁸. Einige davon sind in den Tests.
- Mit zufälligen Fällen, dass das Ergebnis der Definition von fair entspricht.

## Leistung

Gegen die übliche Variante, die die Wünsche sortiert, auf einem Server mit 4 Kernen:

| | `split` | Sortieren |
|---|---|---|
| 10 | 0,10 µs | 0,14 µs |
| 1.000 | 5,8 µs | 25 µs |
| 1.000.000 | 13 ms | 93 ms |

`split_with` sortiert tatsächlich und brauchte 65 µs bei 1.000. Ein Netzwerk mit 1.000
Verbindungen und 100.000 Flüssen brauchte 28 ms.

## Minimal unterstützte Rust-Version

Rust 1.88. Das Crate hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/waterfill/discussions) für
Fragen.

## Lizenz

[waterfill](https://github.com/fernandodilland/waterfill) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
