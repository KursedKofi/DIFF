use crate::Robot;
use vexide::prelude::*;

impl Robot {
    pub(crate) async fn drive(&mut self) {
        loop {
            self.drivetrain.drive(&self.controller);
            self.lift.drive(&self.controller);
            self.draw_dashboard();
            sleep(Controller::UPDATE_INTERVAL).await;
        }
    }
}
