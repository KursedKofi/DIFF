use vexide::prelude::*;

mod autonomous;
mod dashboard;
mod driver;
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
    Robot::new(peripherals).compete().await;
}
