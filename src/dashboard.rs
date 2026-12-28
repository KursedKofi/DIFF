use crate::Robot;
use core::fmt::Display as Show;
use vexide::{
    display::{Display, Font, FontFamily, FontSize, Rect, RenderMode, Text},
    prelude::*,
    smart::{SmartDeviceType, SmartPort},
};

const OWNED: [u8; 1] = [1]; // ports Robot already uses
const ROWS: usize = 8;
type Color = (u8, u8, u8);
const BG: Color = (0, 0, 0);
const WHITE: Color = (220, 220, 220);
const GREEN: Color = (120, 200, 140);
const YELLOW: Color = (220, 200, 110);
const RED: Color = (200, 80, 80);
const CYAN: Color = (110, 200, 230);
const DIM: Color = (60, 60, 60);

enum Device {
    Motor(Motor),
    Rotation(RotationSensor),
    Other(SmartDeviceType),
    Optical(OpticalSensor),
    Distance(DistanceSensor),
    Imu(InertialSensor),
}

#[derive(Default)]
pub(crate) struct Dashboard {
    devices: Vec<(u8, Device)>,
    logs: Vec<String>,
    page: usize,
    show_logs: bool,
    presses: i32,
}

type Row = (String, Option<f64>, f64, String);

fn push(logs: &mut Vec<String>, msg: String) {
    if !logs.contains(&msg) {
        if logs.len() == ROWS {
            logs.remove(0);
        }
        logs.push(msg);
    }
}

fn read<T, E: Show>(logs: &mut Vec<String>, port: u8, r: Result<T, E>) -> Option<T> {
    r.map_err(|e| push(logs, format!("P{port}: {e}"))).ok()
}

fn motor_row(logs: &mut Vec<String>, name: &str, port: u8, m: &Motor) -> Row {
    let s = read(logs, port, m.velocity());
    let p = read(logs, port, m.power());
    let t = read(logs, port, m.temperature());
    let info = match (s, p, t) {
        (Some(s), Some(p), Some(t)) => format!("{s:.0}rpm {p:.1}W {t:.0}C"),
        _ => "N/A".to_string(),
    };
    (format!("{name} P{port}"), s, 600.0, info)
}

fn put(d: &mut Display, s: &str, x: i16, y: i16, c: Color) {
    let font = Font::new(FontSize::SMALL, FontFamily::Monospace);
    d.draw_text(&Text::from_string(s, font, [x, y]), c, None);
}

fn line(d: &mut Display, x1: i16, y1: i16, x2: i16, y2: i16, c: Color) {
    d.fill(&Rect::new([x1, y1], [x2 + 1, y2 + 1]), c);
}

fn panel(d: &mut Display, num: &str, title: &str, x1: i16, y1: i16, x2: i16, y2: i16, c: Color) {
    line(d, x1 + 2, y1, x2 - 2, y1, c);
    line(d, x1 + 2, y2, x2 - 2, y2, c);
    line(d, x1, y1 + 2, x1, y2 - 2, c);
    line(d, x2, y1 + 2, x2, y2 - 2, c);
    for (x, y) in [
        (x1 + 1, y1 + 1),
        (x2 - 1, y1 + 1),
        (x1 + 1, y2 - 1),
        (x2 - 1, y2 - 1),
    ] {
        line(d, x, y, x, y, c);
    }
    if title.is_empty() {
        return;
    }
    let end = x1 + 30 + title.len() as i16 * 8;
    line(d, x1 + 10, y1, end, y1, BG);
    line(d, x1 + 10, y1, x1 + 10, y1 + 5, c);
    line(d, end, y1, end, y1 + 5, c);
    put(d, num, x1 + 14, y1 - 7, RED);
    put(d, title, x1 + 24, y1 - 6, WHITE);
}

fn meter(d: &mut Display, x: i16, y: i16, ratio: f64) {
    let lit = (ratio.min(1.0) * 20.0).round() as i16;
    for i in 0..20 {
        let c = match i {
            _ if i >= lit => DIM,
            0..7 => GREEN,
            7..12 => (180, 230, 130),
            12..16 => YELLOW,
            _ => RED,
        };
        line(d, x + i * 7, y, x + i * 7 + 5, y + 9, c);
    }
}

fn draw_rows(d: &mut Display, rows: &[&Row], skip: usize, take: usize, top: i16) {
    for (i, (label, value, max, info)) in rows.iter().copied().skip(skip).take(take).enumerate() {
        let y = top + 19 * i as i16;
        let name: String = label.chars().take(15).collect();
        put(d, &name, 10, y, WHITE);
        meter(d, 140, y, value.map_or(0.0, |v| v.abs() / max));
        put(d, info, 290, y, CYAN);
    }
}

#[allow(dead_code)]
impl Robot {
    pub(crate) fn log(&mut self, msg: String) {
        push(&mut self.dash.logs, msg);
    }

    fn scan(&mut self) {
        for n in 1..=21u8 {
            if OWNED.contains(&n) || self.dash.devices.iter().any(|(p, _)| *p == n) {
                continue;
            }
            // SAFETY: ports used elsewhere are listed in OWNED and skipped
            let port = unsafe { SmartPort::new(n) };
            let Some(kind) = port.device_type() else {
                continue;
            };
            let device = match kind {
                SmartDeviceType::Motor => {
                    Device::Motor(Motor::new(port, Gearset::Blue, Direction::Forward))
                }
                SmartDeviceType::Rotation => {
                    Device::Rotation(RotationSensor::new(port, Direction::Forward))
                }
                SmartDeviceType::Optical => Device::Optical(OpticalSensor::new(port)),
                SmartDeviceType::Distance => Device::Distance(DistanceSensor::new(port)),
                SmartDeviceType::Imu => Device::Imu(InertialSensor::new(port)),
                other => Device::Other(other),
            };
            self.dash.devices.push((n, device));
        }
        self.dash.devices.sort_by_key(|(p, _)| *p);
    }

    pub(crate) fn draw_dashboard(&mut self) {
        self.scan();

        let Dashboard {
            devices,
            logs,
            page,
            show_logs,
            presses,
        } = &mut self.dash;
        let port = self.my_motor.port_number();
        let mut rows = vec![motor_row(logs, stringify!(my_motor), port, &self.my_motor)];
        for (port, device) in devices.iter() {
            let port = *port;
            rows.push(match device {
                Device::Motor(m) => motor_row(logs, "motor", port, m),
                Device::Rotation(r) => {
                    let a =
                        read(logs, port, r.position()).map(|a| a.as_degrees().rem_euclid(360.0));
                    let info = a.map_or("N/A".to_string(), |a| format!("{a:.1} deg"));
                    (format!("rot P{port}"), a, 360.0, info)
                }
                Device::Optical(o) => {
                    let hue = read(logs, port, o.hue());
                    let near = read(logs, port, o.proximity());
                    let info = match (hue, near) {
                        (Some(h), Some(p)) => format!("hue {h:.0} prox {p:.2}"),
                        _ => "N/A".to_string(),
                    };
                    (format!("optical P{port}"), hue, 360.0, info)
                }
                Device::Distance(s) => {
                    let mm = read(logs, port, s.object())
                        .flatten()
                        .map(|o| o.distance as f64);
                    let info = mm.map_or("no object".to_string(), |v| format!("{v:.0} mm"));
                    (format!("distance P{port}"), mm, 2000.0, info)
                }
                Device::Imu(imu) => {
                    let h = read(logs, port, imu.heading()).map(|a| a.as_degrees());
                    let info = h.map_or("N/A".to_string(), |v| format!("{v:.1} deg"));
                    (format!("imu P{port}"), h, 360.0, info)
                }
                Device::Other(kind) => (format!("{kind:?} P{port}"), None, 1.0, "online".into()),
            });
        }

        let (motors, sensors): (Vec<&Row>, Vec<&Row>) = rows.iter().partition(|r| r.2 == 600.0);
        let pages = motors
            .len()
            .div_ceil(4)
            .max(sensors.len().div_ceil(3))
            .max(1);
        let touch = self.display.touch_status();
        if touch.press_count != *presses {
            *presses = touch.press_count;
            if touch.point.y >= 182 {
                match touch.point.x {
                    ..160 if pages > 1 => *page = (*page + pages - 1) % pages,
                    160..320 if pages > 1 => *page = (*page + 1) % pages,
                    320.. => *show_logs = !*show_logs,
                    _ => {}
                }
            }
        }
        *page = (*page).min(pages - 1);

        let d = &mut self.display;
        d.set_render_mode(RenderMode::DoubleBuffered);
        d.fill(&Rect::new([0, 0], [479, 239]), BG);

        if *show_logs {
            panel(d, "2", "logs", 2, 9, 477, 172, (130, 80, 80));
            for (i, msg) in logs.iter().enumerate() {
                let short: String = msg.chars().take(55).collect();
                put(d, &short, 12, 20 + 19 * i as i16, WHITE);
            }
        } else {
            panel(d, "1", "motors", 2, 9, 477, 96, (85, 110, 85));
            panel(d, "2", "sensors", 2, 106, 477, 172, (120, 100, 180));
            if pages > 1 {
                line(d, 424, 9, 464, 9, BG);
                put(d, &format!("{}/{pages}", *page + 1), 430, 3, WHITE);
            }
            draw_rows(d, &motors, *page * 4, 4, 19);
            draw_rows(d, &sensors, *page * 3, 3, 115);
        }

        let third = if *show_logs { "devices" } else { "logs" };
        for (label, x) in [("< prev", 2), ("next >", 162), (third, 322)] {
            if x < 322 && (pages == 1 || *show_logs) {
                continue;
            }
            panel(d, "", "", x, 182, x + 155, 237, (90, 80, 150));
            put(d, label, x + 52, 204, WHITE);
        }
        d.render();
    }
}
