use crate::feather::systems::*;
use vexide::{
    display::{Display, Rect},
    prelude::*,
    smart::motor::BrakeMode,
};

const LOGO: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/logo.rgb"));
const GEARSET_DRIVE: Gearset = Gearset::Blue;

#[allow(dead_code)]
pub(crate) struct Robot {
    // Core
    pub(crate) dash: crate::feather::dashboard::Dashboard,
    pub(crate) display: Display,
    pub(crate) controller: Controller,

    // Drivetrainconst RIGHT_DRIVE: Direction = Direction::Reverse;
    pub(crate) drivetrain: Drivetrain,
    pub(crate) lift: Drivetrain,
    pub(crate) arm: Motor,
}

#[allow(dead_code)]
impl Robot {
    pub(crate) async fn show_logo(&mut self) {
        for (i, p) in LOGO.chunks_exact(3).enumerate() {
            let x = 190 + (i % 100) as i16;
            let y = 70 + (i / 100) as i16;
            self.display
                .fill(&Rect::new([x, y], [x + 1, y + 1]), (p[0], p[1], p[2]));
        }
        sleep(core::time::Duration::from_secs(2)).await;
    }
    pub(crate) fn new(peripherals: Peripherals) -> Self {
        Self {
            // Core
            dash: Default::default(),
            display: peripherals.display,
            controller: peripherals.primary_controller,

            drivetrain: Drivetrain {
                motors: vec![
                    // Left
                    DMotor {
                        motor: Motor::new(peripherals.port_1, GEARSET_DRIVE, Direction::Reverse),
                        side: Side::Left,
                    },
                    DMotor {
                        motor: Motor::new(peripherals.port_2, GEARSET_DRIVE, Direction::Forward),
                        side: Side::Left,
                    },
                    DMotor {
                        motor: Motor::new(peripherals.port_3, GEARSET_DRIVE, Direction::Reverse),
                        side: Side::Left,
                    },
                    DMotor {
                        motor: Motor::new(peripherals.port_4, GEARSET_DRIVE, Direction::Forward),
                        side: Side::Left,
                    },
                    // Right
                    DMotor {
                        motor: Motor::new(peripherals.port_5, GEARSET_DRIVE, Direction::Reverse),
                        side: Side::Right,
                    },
                    DMotor {
                        motor: Motor::new(peripherals.port_6, GEARSET_DRIVE, Direction::Forward),
                        side: Side::Right,
                    },
                    DMotor {
                        motor: Motor::new(peripherals.port_7, GEARSET_DRIVE, Direction::Reverse),
                        side: Side::Right,
                    },
                    DMotor {
                        motor: Motor::new(peripherals.port_8, GEARSET_DRIVE, Direction::Forward),
                        side: Side::Right,
                    },
                ],
                direction: DrivetrainDirection::Normal,
                control_scheme: ControlScheme::Curvature,
                brake_mode: BrakeMode::Coast,
                max_voltage: 12,
                min_voltage: -12,
            },

            lift: Drivetrain {
                motors: vec![
                    DMotor {
                        motor: Motor::new(peripherals.port_9, Gearset::Blue, Direction::Forward),
                        side: Side::Left,
                    },
                    DMotor {
                        motor: Motor::new(peripherals.port_10, Gearset::Blue, Direction::Forward),
                        side: Side::Right,
                    },
                ],
                direction: DrivetrainDirection::Normal,
                control_scheme: ControlScheme::LeftBumpers,
                brake_mode: BrakeMode::Hold,
                max_voltage: 12,
                min_voltage: -12,
            },

            arm: Motor::new(peripherals.port_11, Gearset::Green, Direction::Forward),
        }
    }

    pub(crate) fn draw_dashboard(&mut self) {
        let mine = self.drivetrain.named_motors();
        self.dash.draw(&mut self.display, &mine, &[]);
    }
}
