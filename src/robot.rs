use crate::feather::systems::*;
use vexide::{
    display::{Display, Rect},
    prelude::*,
    smart::motor::BrakeMode,
};

const LOGO: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/logo.rgb"));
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
    pub(crate) lift: Drivetrain,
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
                    // Left
                    left(peripherals.port_1),
                    right(peripherals.port_2),
                    left(peripherals.port_3),
                    right(peripherals.port_4),
                    // Right
                    left(peripherals.port_5),
                    right(peripherals.port_6),
                    left(peripherals.port_7),
                    right(peripherals.port_8),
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
        }
    }

    pub(crate) fn draw_dashboard(&mut self) {
        let mine = self.drivetrain.named_motors();
        self.dash.draw(&mut self.display, &mine, &[]);
    }
}
