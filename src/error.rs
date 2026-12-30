use core::fmt;

/// Why something cannot be divided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// What was promised with [`at_least`](crate::Want::at_least) adds up to this, which is more
    /// than what there is.
    NotEnough(u128),
    /// The capacity of this link is negative or not a number.
    Capacity(usize),
    /// This flow goes through a link that does not exist.
    Link {
        /// The number of the flow.
        flow: usize,
        /// The link that does not exist.
        link: usize,
    },
    /// The limit of this flow is negative or not a number.
    Limit(usize),
    /// Nothing stops this flow: it has no limit, and no link with one.
    Endless(usize),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotEnough(needed) => write!(f, "it needs at least {needed}"),
            Self::Capacity(link) => write!(f, "the capacity of link {link} is not valid"),
            Self::Link { flow, link } => {
                write!(f, "flow {flow} uses link {link}, which does not exist")
            }
            Self::Limit(flow) => write!(f, "the limit of flow {flow} is not valid"),
            Self::Endless(flow) => write!(f, "nothing limits flow {flow}"),
        }
    }
}

impl core::error::Error for Error {}
