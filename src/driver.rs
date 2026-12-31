use crate::Robot;
use vexide::{prelude::*, smart::motor::BrakeMode};

fn arm(motor: &mut Motor, controller: &Controller) {
    const MAX_VOLTAGE: f64 = 12.0;

    let state = controller.state().unwrap_or_default();
    let power = f64::from(state.button_b.is_pressed()) - f64::from(state.button_x.is_pressed());

    if power == 0.0 {
        let _ = motor.brake(BrakeMode::Hold);
    } else {
        let _ = motor.set_voltage(power * MAX_VOLTAGE);
    }
}

impl Robot {
    pub(crate) async fn drive(&mut self) {
        loop {
            let controller = &self.controller;
            self.drivetrain.drive(controller);
            self.lift.drive(controller);

            arm(&mut self.arm, controller);

            self.draw_dashboard();
            sleep(Controller::UPDATE_INTERVAL).await;
        }
    }
}
