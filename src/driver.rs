use crate::Robot;
use core::time::Duration;
use vexide::prelude::*;

impl Robot {
    pub(crate) async fn drive(&mut self) {
        loop {
            let state = self.controller.state().unwrap_or_default();
            let volts = state.left_stick.y() * 12.0;
            self.my_motor.set_voltage(volts).ok();

            self.draw_dashboard();
            sleep(Duration::from_millis(20)).await;
        }
    }
}
