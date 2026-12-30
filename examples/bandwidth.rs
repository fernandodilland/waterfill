//! Three downloads share a connection, and then a network with a narrow link.

use waterfill::{Network, Want, split, split_with};

fn main() -> Result<(), waterfill::Error> {
    // They want 10, 50 and 80, and there are 100.
    println!("{:?}", split(100, &[10, 50, 80]));

    // The first one is a call, that always needs 8. The second one paid for twice as much.
    let wants = [
        Want::up_to(10).at_least(8),
        Want::any().weight(2),
        Want::any(),
    ];
    for capacity in [100, 20, 9] {
        println!("{capacity}: {:?}", split_with(capacity, &wants)?);
    }

    // The office has 100, and the link with the other office 30.
    let mut network = Network::new(&[100.0, 30.0]);
    network.flow(&[0]);
    network.flow(&[0, 1]);
    network.flow(&[1]).up_to(5.0);
    println!("{:?}", network.solve()?);
    Ok(())
}
