//! Divides a limited resource fairly: nobody gets more than what they want, and what is left goes
//! to the others.
//!
//! There are 100 Mb/s, and three downloads that want 10, 50 and 80. If each one gets a third, 23
//! are not used. If they are divided in proportion, the one that asks for more takes it from the
//! others. The fair way is as pouring water in glasses of different heights: the level is the
//! same in all of them, except in the ones that are already full.
//!
//! ```
//! assert_eq!(waterfill::split(100, &[10, 50, 80]), [10, 45, 45]);
//! ```
//!
//! - [`split`] is for whole numbers: bytes, connections, columns, units. The sum is exact.
//! - [`split_with`] also has weights and promises.
//! - [`Network`] is for several resources at the same time, such as the links of a network.
//!
//! This is called max-min fairness: nobody can get more without taking it from another one that
//! has the same or less. With whole units, that is up to one unit. With weights, what counts is
//! what each one has divided by its weight.
//!
//! It does not need the standard library, only `alloc`.
//!
//! # Method
//!
//! `split` raises the level with what is left, divided by the ones that want more. `split_with`
//! sorts the levels where each one starts and stops growing, and compares them without rounding.
//! `Network` finds the link that fills first, stops its flows, and goes on: J. M. Jaffe,
//! "Bottleneck flow control", IEEE Transactions on Communications 29(7), 1981, and D. Bertsekas and
//! R. Gallager, "Data networks", 2nd edition, 1992, section 6.5.2.

#![no_std]

extern crate alloc;

mod error;
mod network;
mod split;

pub use error::Error;
pub use network::{Flow, Network};
pub use split::{Want, split, split_in_place, split_with};
