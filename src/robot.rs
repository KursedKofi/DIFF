use vexide::{display::Display, prelude::*};

pub(crate) struct Robot {
    pub(crate) display: Display,
    pub(crate) dash: crate::dashboard::Dashboard,
    pub(crate) my_motor: Motor,
    pub(crate) controller: Controller,
}

impl Robot {
    pub(crate) fn new(peripherals: Peripherals) -> Self {
        Self {
            display: peripherals.display,
            dash: Default::default(),
            my_motor: Motor::new(peripherals.port_1, Gearset::Blue, Direction::Forward),
            controller: peripherals.primary_controller,
        }
    }
}
