use crate::Robot;

impl Robot {
    pub(crate) async fn autonomous(&mut self) {
        self.my_motor.set_voltage(6.0).ok();
    }
}
