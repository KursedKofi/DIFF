use vexide::prelude::*;

pub(crate) struct Robot {
    pub(crate) my_motor: Motor,
}

impl Robot {
    pub(crate) fn new(peripherals: Peripherals) -> Self {
        Self {
            my_motor: Motor::new(peripherals.port_1, Gearset::Blue, Direction::Forward),
        }
    }
}
