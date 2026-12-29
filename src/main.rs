use vexide::prelude::*;

mod autonomous;
mod driver;
mod feather;
mod robot;

use crate::robot::Robot;

impl Compete for Robot {
    async fn autonomous(&mut self) {
        self.autonomous().await;
    }

    async fn driver(&mut self) {
        self.drive().await;
    }
}

#[vexide::main(banner(enabled = false))]
async fn main(peripherals: Peripherals) {
    let mut robot = Robot::new(peripherals);
    robot.show_logo().await;
    robot.compete().await;
    //Robot::new(peripherals).compete().await;
}
