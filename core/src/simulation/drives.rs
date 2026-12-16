//! Ideal sampled converters and balanced, surface-magnet synchronous drive.
use crate::Result;

pub(super) struct Pwm {
    bus: f64,
    bipolar: bool,
    ticks: usize,
    on: usize,
    held: f64,
}
impl Pwm {
    pub fn new(bus: f64, hz: f64, step: f64, bipolar: bool) -> Result<Self> {
        let ticks = 1. / (hz * step);
        if !bus.is_finite()
            || bus <= 0.
            || !(2.0..=1e9).contains(&ticks.round())
            || (ticks - ticks.round()).abs() > 1e-8
        {
            return Err(
                "PWM : bus positif et période multiple entière du pas (au moins deux pas) attendus"
                    .into(),
            );
        }
        Ok(Self {
            bus,
            bipolar,
            ticks: ticks.round() as usize,
            on: 0,
            held: 0.,
        })
    }
    fn width(&self, u: f64) -> usize {
        let duty = if self.bipolar {
            0.5 * (u.clamp(-1., 1.) + 1.)
        } else {
            u.clamp(0., 1.)
        };
        (duty * self.ticks as f64).round() as usize
    }
    pub fn output(&self, tick: Option<usize>, u: f64) -> f64 {
        let Some(k) = tick else { return self.held };
        let phase = k % self.ticks;
        let width = if phase == 0 { self.width(u) } else { self.on };
        if phase < width {
            self.bus
        } else if self.bipolar {
            -self.bus
        } else {
            0.
        }
    }
    pub fn commit(&mut self, k: usize, u: f64, y: f64) {
        if k.is_multiple_of(self.ticks) {
            self.on = self.width(u);
        }
        self.held = y;
    }
}

enum Output {
    Speed,
    Angle,
    CurrentA,
    D,
    Q,
    Torque,
}
pub(super) struct Motor {
    start: usize,
    p: f64,
    r: f64,
    l: f64,
    flux: f64,
    inertia: f64,
    friction: f64,
    load: f64,
    output: Output,
}
impl Motor {
    pub fn new(
        num: impl Fn(&str, f64) -> Result<f64>,
        signal: &str,
        state: &mut Vec<f64>,
    ) -> Result<Self> {
        let m = Self {
            start: state.len(),
            p: num("PolePairs", 2.)?,
            r: num("StatorR", 1.)?,
            l: num("StatorL", 0.05)?,
            flux: num("MagnetFlux", 0.1)?,
            inertia: num("Inertia", 0.01)?,
            friction: num("Friction", 0.01)?,
            load: num("LoadTorque", 0.)?,
            output: match signal {
                "speed" => Output::Speed,
                "angle" => Output::Angle,
                "currentA" => Output::CurrentA,
                "id" => Output::D,
                "iq" => Output::Q,
                "torque" => Output::Torque,
                _ => return Err("Sortie PMSM inconnue".into()),
            },
        };
        let init = [
            num("InitialD", 0.)?,
            num("InitialQ", 0.)?,
            num("InitialSpeed", 0.)?,
            num("InitialAngle", 0.)?,
        ];
        if m.p.fract() != 0.
            || !(1.0..=128.).contains(&m.p)
            || [m.r, m.l, m.flux, m.inertia]
                .iter()
                .any(|&v| !v.is_finite() || v <= 0.)
            || m.friction < 0.
            || !m.friction.is_finite()
            || !m.load.is_finite()
            || init.iter().any(|v| !v.is_finite())
        {
            return Err("Paramètres PMSM invalides".into());
        }
        state.extend(init);
        Ok(m)
    }
    fn torque(&self, iq: f64) -> f64 {
        1.5 * self.p * self.flux * iq
    }
    pub fn output(&self, x: &[f64]) -> f64 {
        let x = &x[self.start..];
        match self.output {
            Output::Speed => x[2],
            Output::Angle => x[3],
            Output::D => x[0],
            Output::Q => x[1],
            Output::Torque => self.torque(x[1]),
            Output::CurrentA => {
                let (s, c) = (self.p * x[3]).sin_cos();
                c * x[0] - s * x[1]
            }
        }
    }
    pub fn derivative(&self, x: &[f64], [va, vb, vc]: [f64; 3], dx: &mut [f64]) {
        let x = &x[self.start..];
        let dx = &mut dx[self.start..];
        let (id, iq, w) = (x[0], x[1], x[2]);
        let (s, c) = (self.p * x[3]).sin_cos();
        // Floating neutral, amplitude-preserving Clarke/Park, d-axis on phase A at zero.
        let alpha = (2. * va - vb - vc) / 3.;
        let beta = (vb - vc) / 3_f64.sqrt();
        let we = self.p * w;
        dx[0] = (alpha * c + beta * s - self.r * id) / self.l + we * iq;
        dx[1] = (beta * c - alpha * s - self.r * iq - we * self.flux) / self.l - we * id;
        dx[2] = (self.torque(iq) - self.load - self.friction * w) / self.inertia;
        dx[3] = w;
    }
}
