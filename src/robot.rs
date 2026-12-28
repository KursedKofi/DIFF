use crate::feather::systems::*;
use vexide::{display::Display, prelude::*};

const LEFT_DRIVE: Direction = Direction::Forward;
const RIGHT_DRIVE: Direction = Direction::Reverse;
const GEARSET_DRIVE: Gearset = Gearset::Blue;

#[allow(dead_code)]
pub(crate) struct Robot {
    // Core
    pub(crate) dash: crate::feather::dashboard::Dashboard,
    pub(crate) display: Display,
    pub(crate) controller: Controller,

    // Drivetrainconst RIGHT_DRIVE: Direction = Direction::Reverse;
    pub(crate) drivetrain: Drivetrain,
}

impl Robot {
    pub(crate) fn new(peripherals: Peripherals) -> Self {
        let left = |port| DMotor {
            motor: Motor::new(port, GEARSET_DRIVE, LEFT_DRIVE),
            side: Side::Left,
        };
        let right = |port| DMotor {
            motor: Motor::new(port, GEARSET_DRIVE, RIGHT_DRIVE),
            side: Side::Right,
        };

        Self {
            // Core
            dash: Default::default(),
            display: peripherals.display,
            controller: peripherals.primary_controller,

            drivetrain: Drivetrain {
                motors: vec![
                    left(peripherals.port_1),
                    left(peripherals.port_2),
                    left(peripherals.port_3),
                    left(peripherals.port_4),
                    right(peripherals.port_5),
                    right(peripherals.port_6),
                    right(peripherals.port_7),
                    right(peripherals.port_8),
                ],
                direction: DrivetrainDirection::Normal,
                control_scheme: ControlScheme::SplitArcade,
                max_voltage: 12,
                min_voltage: -12,
            },
        }
    }

    pub(crate) fn draw_dashboard(&mut self) {
        let mine = self.drivetrain.named_motors();
        self.dash.draw(&mut self.display, &mine, &[]);
    }
}
