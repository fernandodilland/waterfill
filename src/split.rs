use crate::Error;
use alloc::vec::Vec;
use core::cmp::Reverse;

/// Divides what there is between the ones that want it. All of them get the same, except the
/// ones that want less, that get what they want.
///
/// It uses all the capacity, or gives everything that they want if it is less. When it cannot be
/// divided exactly, the first ones that want more get one more.
///
/// ```
/// use waterfill::split;
///
/// assert_eq!(split(100, &[10, 50, 80]), [10, 45, 45]);
/// assert_eq!(split(100, &[10, 50, 20]), [10, 50, 20]);
/// assert_eq!(split(11, &[9, 9, 1, 9]), [4, 3, 1, 3]);
/// ```
#[must_use]
pub fn split(capacity: u64, wants: &[u64]) -> Vec<u64> {
    let mut shares = wants.to_vec();
    split_in_place(capacity, &mut shares);
    shares
}

/// The same as [`split`], but changes what each one wants for what it gets. It does not need
/// more memory.
///
/// ```
/// let mut connections = [10, 50, 80];
/// waterfill::split_in_place(100, &mut connections);
/// assert_eq!(connections, [10, 45, 45]);
/// ```
pub fn split_in_place(capacity: u64, wants: &mut [u64]) {
    // The level only goes up. In each step, what is left or the number of the ones that want
    // more is at most half, so there are few.
    let mut level = 0;
    let mut extra = loop {
        let given: u64 = wants.iter().map(|want| level.min(*want)).sum();
        let more = wants.iter().map(|want| u64::from(*want > level)).sum();
        let left = capacity - given;
        match left.checked_div(more) {
            None => break 0,
            Some(0) => break left,
            Some(step) => level += step,
        }
    };
    for want in wants.iter_mut().filter(|want| **want > level) {
        *want = level + u64::from(extra > 0);
        extra = extra.saturating_sub(1);
    }
}

/// How much someone wants, for [`split_with`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Want {
    most: u64,
    least: u64,
    weight: u32,
}

impl Want {
    /// It never gets more than this.
    #[must_use]
    pub const fn up_to(most: u64) -> Self {
        Self {
            most,
            least: 0,
            weight: 1,
        }
    }

    /// It accepts everything that there is.
    #[must_use]
    pub const fn any() -> Self {
        Self::up_to(u64::MAX)
    }

    /// With 2, it gets twice as much as the ones with 1. With 0, it only gets what is promised.
    #[must_use]
    pub const fn weight(mut self, weight: u32) -> Self {
        self.weight = weight;
        self
    }

    /// Promises that it gets this, or all it wants if it is less. It is part of its share, not
    /// something more.
    #[must_use]
    pub const fn at_least(mut self, least: u64) -> Self {
        self.least = least;
        self
    }

    fn least(&self) -> u64 {
        self.least.min(self.most)
    }
}

impl From<u64> for Want {
    fn from(most: u64) -> Self {
        Self::up_to(most)
    }
}

/// Divides what there is, with weights and promises.
///
/// All of them get the same for each unit of weight, except the ones that want less, or were
/// promised more. When it cannot be divided exactly, each one is at less than one unit of the
/// exact share: the units that are left go to the ones that lose the largest fraction, and to the
/// first ones if it is the same.
///
/// ```
/// use waterfill::{Want, split_with};
///
/// let shares = split_with(100, &[
///     Want::any().weight(3),
///     Want::any(),
///     Want::up_to(8),
///     Want::any().at_least(40),
/// ])?;
/// assert_eq!(shares, [39, 13, 8, 40]);
/// # Ok::<(), waterfill::Error>(())
/// ```
///
/// # Errors
///
/// If there is not enough for what was promised.
pub fn split_with(capacity: u64, wants: &[Want]) -> Result<Vec<u64>, Error> {
    let promised = wants.iter().map(|want| u128::from(want.least())).sum();
    if promised > u128::from(capacity) {
        return Err(Error::NotEnough(promised));
    }
    // While the level goes up, each one starts to grow when it passes what was promised, and
    // stops with what it wants.
    let mut steps = Vec::with_capacity(2 * wants.len());
    for (index, want) in wants.iter().enumerate().filter(|(_, want)| want.weight > 0) {
        steps.push((Level(want.least(), want.weight), index, true));
        steps.push((Level(want.most, want.weight), index, false));
    }
    steps.sort_by(|(a, ..), (b, ..)| a.cmp(b));

    let mut shares: Vec<u64> = wants.iter().map(Want::least).collect();
    let mut growing = alloc::vec![false; wants.len()];
    // What there is for the ones that grow, and how much they weigh.
    let mut left = u128::from(capacity) - promised;
    let mut weight = 0;
    for (Level(amount, per), index, starts) in steps {
        if left * u128::from(per) < weight * u128::from(amount) {
            break;
        }
        growing[index] = starts;
        if starts {
            left += u128::from(amount);
            weight += u128::from(per);
        } else {
            left -= u128::from(amount);
            weight -= u128::from(per);
            shares[index] = amount;
        }
    }

    let mut fractions = Vec::new();
    for (index, want) in wants
        .iter()
        .enumerate()
        .filter(|(index, _)| growing[*index])
    {
        let exact = left * u128::from(want.weight);
        shares[index] = u64::try_from(exact / weight).unwrap_or(want.most);
        fractions.push((Reverse(exact % weight), index));
    }
    let given: u128 = fractions
        .iter()
        .map(|(_, index)| u128::from(shares[*index]))
        .sum();
    fractions.sort_unstable();
    for (_, index) in fractions
        .iter()
        .zip(given..left)
        .map(|(fraction, _)| fraction)
    {
        shares[*index] += 1;
    }
    Ok(shares)
}

/// An amount for each unit of weight.
#[derive(Debug, Clone, Copy)]
struct Level(u64, u32);

impl Level {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        let scaled = |a: &Self, b: &Self| u128::from(a.0) * u128::from(b.1);
        scaled(self, other).cmp(&scaled(other, self))
    }
}
