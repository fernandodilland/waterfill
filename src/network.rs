use crate::Error;
use alloc::collections::BinaryHeap;
use alloc::vec::Vec;
use core::cmp::{Ordering, Reverse};

/// Several resources, and what uses more than one at the same time: a transfer that goes through
/// some links, or a task that needs processor and memory.
///
/// ```
/// use waterfill::Network;
///
/// let mut network = Network::new(&[10.0, 4.0]);
/// network.flow(&[0]);
/// network.flow(&[0, 1]);
/// network.flow(&[1]);
///
/// // The second link is the narrow one, and the first flow uses what the others cannot.
/// assert_eq!(network.solve()?, [8.0, 2.0, 2.0]);
/// # Ok::<(), waterfill::Error>(())
/// ```
#[derive(Debug, Clone)]
pub struct Network {
    capacities: Vec<f64>,
    flows: Vec<Flow>,
}

/// What uses some links of a [`Network`]. It takes the same from each of them.
#[derive(Debug, Clone)]
pub struct Flow {
    links: Vec<usize>,
    weight: u32,
    most: f64,
}

impl Flow {
    /// With 2, it gets twice as much as the ones with 1 in the same link. With 0, nothing.
    pub fn weight(&mut self, weight: u32) -> &mut Self {
        self.weight = weight;
        self
    }

    /// It never gets more than this.
    pub fn up_to(&mut self, most: f64) -> &mut Self {
        self.most = most;
        self
    }
}

impl Network {
    /// The capacity of each link. It can be infinite.
    #[must_use]
    pub fn new(capacities: &[f64]) -> Self {
        Self {
            capacities: capacities.to_vec(),
            flows: Vec::new(),
        }
    }

    /// Adds a flow that goes through these links, by their position. If a link is repeated, it
    /// uses it that many times.
    pub fn flow(&mut self, links: &[usize]) -> &mut Flow {
        self.flows.push(Flow {
            links: links.to_vec(),
            weight: 1,
            most: f64::INFINITY,
        });
        let last = self.flows.len() - 1;
        &mut self.flows[last]
    }

    /// How much each flow gets, in the order in which they were added.
    ///
    /// Nobody can get more without taking it from another one that has the same or less for each
    /// unit of weight. The links can be over their capacity only by the rounding of the last
    /// digits.
    ///
    /// # Errors
    ///
    /// If a capacity, a link or a limit is not valid, or nothing limits a flow.
    pub fn solve(&self) -> Result<Vec<f64>, Error> {
        self.check()?;
        let mut users = alloc::vec![Vec::new(); self.capacities.len()];
        for (index, flow) in self.flows.iter().enumerate() {
            for &link in &flow.links {
                users[link].push(index);
            }
        }
        let nothing = |flow: &Flow| (flow.weight == 0).then_some(0.0);
        let mut shares: Vec<Option<f64>> = self.flows.iter().map(nothing).collect();
        // The level of all the flows goes up until a link is full or a flow has its limit. When
        // a flow stops, its links can only fill later than what they said.
        let mut next = BinaryHeap::new();
        for (index, flow) in self
            .flows
            .iter()
            .enumerate()
            .filter(|(_, flow)| flow.weight > 0)
        {
            next.push(Reverse(Next(
                flow.most / f64::from(flow.weight),
                Stop::Flow(index),
            )));
        }
        for (index, users) in users.iter().enumerate() {
            next.push(Reverse(Next(
                self.level(index, users, &shares),
                Stop::Link(index),
            )));
        }
        while let Some(Reverse(Next(level, stop))) = next.pop() {
            match stop {
                Stop::Flow(index) => {
                    shares[index].get_or_insert(self.flows[index].most);
                }
                Stop::Link(index) => {
                    let now = self.level(index, &users[index], &shares);
                    if now > level {
                        next.push(Reverse(Next(now, stop)));
                        continue;
                    }
                    for &flow in &users[index] {
                        shares[flow].get_or_insert(now * f64::from(self.flows[flow].weight));
                    }
                }
            }
        }
        Ok(shares.into_iter().map(Option::unwrap_or_default).collect())
    }

    /// The level at which a link is full, if the flows that have not stopped go on.
    fn level(&self, link: usize, users: &[usize], shares: &[Option<f64>]) -> f64 {
        let (mut left, mut weight) = (self.capacities[link], 0.0);
        for &flow in users {
            match shares[flow] {
                Some(share) => left -= share,
                None => weight += f64::from(self.flows[flow].weight),
            }
        }
        if weight > 0.0 {
            left.max(0.0) / weight
        } else {
            f64::INFINITY
        }
    }

    fn check(&self) -> Result<(), Error> {
        let valid = |number: f64| number >= 0.0;
        if let Some(link) = self
            .capacities
            .iter()
            .position(|capacity| !valid(*capacity))
        {
            return Err(Error::Capacity(link));
        }
        for (index, flow) in self.flows.iter().enumerate() {
            if let Some(&link) = flow
                .links
                .iter()
                .find(|link| **link >= self.capacities.len())
            {
                return Err(Error::Link { flow: index, link });
            }
            if !valid(flow.most) {
                return Err(Error::Limit(index));
            }
            let capacities = flow.links.iter().map(|link| self.capacities[*link]);
            if !capacities.fold(flow.most, f64::min).is_finite() {
                return Err(Error::Endless(index));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Stop {
    Flow(usize),
    Link(usize),
}

/// What stops at a level, to put it in order.
struct Next(f64, Stop);

impl Ord for Next {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0).then(self.1.cmp(&other.1))
    }
}

impl PartialOrd for Next {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Next {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Next {}
