use crate::feather::dashboard::Watch;
use vexide::prelude::*;

#[allow(dead_code)]
pub enum ControlScheme {
    Tank,
    SingalArcade,
    SplitArcade,
}

#[allow(dead_code)]
pub enum DrivetrainDirection {
    Normal = 1,
    Reverse = -1,
}

#[allow(dead_code)]
pub enum Side {
    Left,
    Right,
}

#[allow(dead_code)]
pub struct DMotor {
    pub motor: Motor,
    pub side: Side,
}

#[allow(dead_code)]
pub struct Drivetrain {
    pub motors: Vec<DMotor>,
    pub direction: DrivetrainDirection,
    pub control_scheme: ControlScheme,
    pub max_voltage: i32,
    pub min_voltage: i32,
}

impl Drivetrain {
    pub(crate) fn named_motors(&self) -> Vec<(String, Watch<'_>)> {
        self.motors
            .iter()
            .map(|m| {
                let name = match m.side {
                    Side::Left => "left_drive",
                    Side::Right => "right_drive",
                };
                (name.to_string(), Watch::Motor(&m.motor))
            })
            .collect()
    }
    pub fn drive(&mut self, controller: &Controller) {
        // if the controller can't be read, this gives zeros and the robot stops
        let state = controller.state().unwrap_or_default();

        let (mut left, mut right) = match self.control_scheme {
            ControlScheme::Tank => (state.left_stick.y(), state.right_stick.y()),
            ControlScheme::SingalArcade => {
                let (y, x) = (state.left_stick.y(), state.left_stick.x());
                (y + x, y - x)
            }
            ControlScheme::SplitArcade => {
                let (y, x) = (state.left_stick.y(), state.right_stick.x());
                (y + x, y - x)
            }
        };

        if let DrivetrainDirection::Reverse = self.direction {
            (left, right) = (-right, -left);
        }

        for m in &mut self.motors {
            let power = match m.side {
                Side::Left => left,
                Side::Right => right,
            };
            let volts = (power * f64::from(self.max_voltage))
                .clamp(f64::from(self.min_voltage), f64::from(self.max_voltage));
            let _ = m.motor.set_voltage(volts);
        }
    }
}
