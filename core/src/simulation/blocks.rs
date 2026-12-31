//! Turn the declarative block parameters into typed operators and initial states.
use super::*;

// Direct form II delays contain w(k-1), w(k-2), ... . Keeping this order
// and scaling gives the specified initial output even when a0 differs from 1.
fn discrete_filter(p: &Value, bindings: &Value) -> Result<State> {
    let prop = |k: &str| p[k].as_str();
    for (key, supported) in [
        ("InputProcessing", "Elements as channels (sample based)"),
        ("NumeratorSource", "Dialog"),
        ("DenominatorSource", "Dialog"),
        ("InitialStatesSource", "Dialog"),
    ] {
        if prop(key).is_some_and(|s| s != supported) {
            return Err(format!("Discrete Filter attend {key} = {supported}"));
        }
    }
    for key in [
        "StateDataTypeStr",
        "NumCoefDataTypeStr",
        "DenCoefDataTypeStr",
        "NumProductDataTypeStr",
        "DenProductDataTypeStr",
        "NumAccumDataTypeStr",
        "DenAccumDataTypeStr",
        "OutDataTypeStr",
    ] {
        if prop(key).is_some_and(|s| {
            !matches!(
                s,
                "double" | "Inherit: Same as input" | "Inherit: Inherit via internal rule"
            )
        }) {
            return Err(format!("Discrete Filter en double attendu · {key}"));
        }
    }
    let mut b = coefficients(prop("Numerator").unwrap_or("[1]"), bindings)?;
    let mut a = coefficients(prop("Denominator").unwrap_or("[1 0.5]"), bindings)?;
    let width = a.len().max(b.len());
    if b.is_empty() || a.is_empty() || width > 17 || a[0] == 0. {
        return Err(
            "Discrete Filter attend des coefficients d’ordre 0 à 16 avec a0 non nul".into(),
        );
    }
    match prop("a0EqualsOne") {
        None | Some("off") => {}
        Some("on") if a[0] == 1. => {}
        _ => return Err("L’option a0EqualsOne exige un premier coefficient égal à 1".into()),
    }
    let transposed = match prop("FilterStructure").unwrap_or("Direct form II") {
        "Direct form I" => return filter::direct_i(&b, &a),
        "Direct form II" => false,
        "Direct form II transposed" if a[0] == 1. => true,
        "Direct form II transposed" => {
            return Err("La forme directe II transposée requiert a0 égal à 1".into())
        }
        _ => return Err("Structure de filtre discret non prise en charge".into()),
    };
    // Polynomials are in ascending powers of z^-1. Padding the tails keeps
    // the current input coefficient in position zero for FIR and IIR filters.
    b.resize(width, 0.);
    a.resize(width, 0.);
    let n = width - 1;
    let direct = b[0] / a[0];
    let mut sys = State {
        a: nalgebra::DMatrix::from_fn(n, n, |i, j| {
            if i == 0 {
                -a[j + 1] / a[0]
            } else if i == j + 1 {
                1.
            } else {
                0.
            }
        }),
        b: nalgebra::DVector::from_fn(n, |i, _| if i == 0 { a[0].recip() } else { 0. }),
        c: nalgebra::DVector::from_fn(n, |i, _| b[i + 1] - direct * a[i + 1]),
        direct,
    };
    if transposed {
        sys.a.transpose_mut();
        std::mem::swap(&mut sys.b, &mut sys.c);
    }
    if !direct.is_finite()
        || sys
            .a
            .iter()
            .chain(&sys.b)
            .chain(&sys.c)
            .any(|x| !x.is_finite())
    {
        return Err("Coefficients de filtre non finis après normalisation".into());
    }
    Ok(sys)
}

pub(super) fn parse(
    b: &Value,
    system: &Value,
    state: &mut Vec<f64>,
    input: f64,
    step: f64,
    inherited: usize,
) -> Result<Block> {
    let bindings = &system["bindings"];
    let mut resolved;
    let mut ports = None;
    let p = if filter::is_filter(b) {
        resolved = b["params"].clone();
        ports = Some(filter::Ports::parse(b, system, &mut resolved)?);
        &resolved
    } else {
        &b["params"]
    };
    let prop = |k: &str| p[k].as_str();
    let num = |key: &str, fallback: f64| {
        prop(key)
            .map(|s| scalar(s, bindings))
            .unwrap_or(Ok(fallback))
    };
    let name = b["name"].as_str().unwrap_or("").to_string();
    let mut kind = b["type"].as_str().unwrap_or("");
    if kind == "Reference"
        && prop("SourceBlock").is_some_and(|v| {
            v.ends_with("/PID Controller") || v.ends_with("/Discrete PID Controller")
        })
    {
        kind = if prop("SourceBlock").unwrap().contains("Discrete") {
            "DiscretePIDController"
        } else {
            "PIDController"
        };
    }
    if kind == "Reference" {
        let path = prop("SourceBlock")
            .unwrap_or("")
            .split_whitespace()
            .collect::<String>();
        kind = match path.as_str() {
            "simulink/Discontinuities/Quantizer" | "dspquant2/Quantizer" => "Quantizer",
            "simulink/Discontinuities/Relay" => "Relay",
            "simulink/Discontinuities/WrapToZero" => "WrapToZero",
            "simulink/Discontinuities/Coulomb&ViscousFriction" => "CoulombFriction",
            "simulink/MathOperations/Polynomial" => "Polynomial",
            "simulink/LogicandBitOperations/CompareToZero" => "CompareToZero",
            "simulink/LogicandBitOperations/IntervalTest" => "IntervalTest",
            "simulink/LogicandBitOperations/IntervalTestDynamic" => "IntervalTestDynamic",
            "simulink/LogicandBitOperations/DetectChange" => "DetectChange",
            "simulink/LogicandBitOperations/DetectIncrease" => "DetectIncrease",
            "simulink/LogicandBitOperations/DetectDecrease" => "DetectDecrease",
            "simulink/LogicandBitOperations/DetectRiseNonnegative" => "DetectRiseNonnegative",
            "simulink/LogicandBitOperations/DetectRisePositive" => "DetectRisePositive",
            "simulink/LogicandBitOperations/DetectFallNegative" => "DetectFallNegative",
            "simulink/LogicandBitOperations/DetectFallNonpositive" => "DetectFallNonpositive",
            "simulink/Discrete/DiscreteFilter" => "DiscreteFilter",
            "simulink/MathOperations/RoundingFunction" => "Rounding",
            "simulink/MathOperations/TrigonometricFunction" => "Trigonometry",
            "simulink/MathOperations/MathFunction" => "Math",
            "simulink/MathOperations/Sqrt" => "Sqrt",
            "simulink/MathOperations/UnaryMinus" => "UnaryMinus",
            "simulink/MathOperations/Sum" => "Sum",
            "simulink/MathOperations/MinMax" => "MinMax",
            _ => kind,
        };
        kind = match path.rsplit('/').next() {
            Some("PulseGenerator") => "DiscretePulseGenerator",
            Some("Ramp") => "Ramp",
            Some("SaturationDynamic") => "SaturationDynamic",
            Some("DeadZoneDynamic") => "DeadZoneDynamic",
            _ => kind,
        };
    }
    if kind == "Reference" && prop("SourceBlock") == Some("simulink/Discrete/Discrete Derivative") {
        kind = "DiscreteDerivative"
    }
    if kind == "Reference"
        && prop("SourceBlock").is_some_and(|s| {
            s.split_whitespace()
                .collect::<String>()
                .ends_with("/CompareToConstant")
        })
    {
        kind = "CompareToConstant";
    }
    if kind == "Reference" && prop("SourceBlock") == Some("cstblocks/LTI System") {
        if prop("IC").is_some_and(|s| !matches!(s, "[]" | "0"))
            || prop("PadeOrder").is_some_and(|s| s != "0")
        {
            return Err("LTI continu sans retard et à état initial nul attendu".into());
        }
        kind = "ContinuousLTI";
    }
    let limited = matches!(kind, "PIDController" | "DiscretePIDController" | "PID")
        && prop("LimitOutput") == Some("on");
    let theta = |key: &str| -> Result<f64> {
        match prop(key)
            .unwrap_or("Forward Euler")
            .trim_start_matches("Integration: ")
        {
            "Forward Euler" => Ok(0.),
            "Backward Euler" => Ok(1.),
            "Trapezoidal" => Ok(0.5),
            _ => Err(format!("Méthode non prise en charge · {key}")),
        }
    };
    for (key, expected) in [
        ("ExternalReset", "none"),
        ("InitialConditionSource", "internal"),
        ("LimitOutput", "off"),
        ("Commented", "off"),
        ("SineType", "Time based"),
        ("TimeSource", "Use simulation time"),
    ] {
        if key == "ExternalReset" && kind == "DiscreteFilter" {
            continue;
        }
        if kind == "Integrator"
            && ((key == "LimitOutput" && prop(key) == Some("on"))
                || (key == "InitialConditionSource" && prop(key) == Some("external")))
        {
            continue;
        }
        if limited && matches!(key, "ExternalReset" | "LimitOutput") {
            continue;
        }
        if prop(key).is_some_and(|s| !s.eq_ignore_ascii_case(expected)) {
            return Err(format!("Option {key} non prise en charge"));
        }
    }
    let fixed_constant =
        kind == "Constant" && prop("SampleTime").is_some_and(|s| s.eq_ignore_ascii_case("inf"));
    if kind == "RateTransition" {
        // An inherited output runs on the base tick in this single-task solver.
        kind = "ZeroOrderHold";
    }

    let pulse = matches!(kind, "DiscretePulseGenerator" | "PulseGenerator");
    let timed = pulse && prop("PulseType").unwrap_or("Time based") == "Time based";
    let mut phase = 0.;
    let sample = if fixed_constant || timed {
        -1.
    } else if let Some(s) = prop("OutPortSampleTime").or_else(|| prop("SampleTime")) {
        if s.trim().starts_with('[') {
            let pair = vector(s)?;
            if pair.len() != 2 {
                return Err("SampleTime attend [période décalage]".into());
            }
            phase = pair[1];
            pair[0]
        } else {
            scalar(s, bindings)?
        }
    } else {
        -1.
    };
    let discrete = kind.starts_with("Detect")
        || (kind.starts_with("Discrete") || pulse) && !timed
        || matches!(
            kind,
            "UnitDelay" | "ZeroOrderHold" | "DigitalClock" | "Delay" | "UniformRandomNumber"
        )
        || matches!(kind, "Constant" | "Step" | "FromWorkspace" | "ToWorkspace") && sample > 0.
        || prop("TimeDomain") == Some("Discrete-time");
    let boundary = matches!(kind, "Inport" | "Outport") && (sample / step - 1.).abs() < 1e-8;
    let period = if discrete {
        if sample == -1. {
            step * inherited as f64
        } else {
            sample
        }
    } else {
        0.
    };
    let ratio = period / step;
    if discrete && (ratio < 1. - 1e-9 || ratio > 1e9 || (ratio - ratio.round()).abs() > 1e-8) {
        return Err("La période doit être un multiple entier positif du pas".into());
    }
    let stride = ratio.round() as usize;
    let offset = (phase / step).round() as usize;
    if phase != 0.
        && (offset == 0
            || offset >= stride
            || (phase / step - offset as f64).abs() > 1e-8
            || sample <= 0.
            || !b["conditionId"].is_null()
            || b["type"] == "RateTransition"
            || !(matches!(
                kind,
                "ZeroOrderHold" | "DigitalClock" | "Step" | "UnitDelay" | "Delay" | "FromWorkspace"
            ) || kind.starts_with("Detect")))
    {
        return Err("Décalage SampleTime attendu sur la grille, entre zéro inclus et la période exclue, pour un bloc discret pris en charge".into());
    }
    if !discrete && !boundary && !matches!(sample, -1. | 0.) {
        return Err("Période explicite sur un bloc sans traitement discret".into());
    }
    let (op, n) = match kind {
        "Integrator"
            if prop("LimitOutput") == Some("on")
                || prop("InitialConditionSource") == Some("external") =>
        {
            let active = prop("LimitOutput") == Some("on");
            let low = if active {
                num("LowerSaturationLimit", f64::NEG_INFINITY)?
            } else {
                f64::NEG_INFINITY
            };
            let high = if active {
                num("UpperSaturationLimit", f64::INFINITY)?
            } else {
                f64::INFINITY
            };
            if low >= high {
                return Err("Bornes de l’intégrateur incorrectes".into());
            }
            let start = state.len();
            let external = prop("InitialConditionSource") == Some("external");
            let initial = if external {
                0.
            } else {
                num("InitialCondition", 0.)?
            };
            if !external && !(low..=high).contains(&initial) {
                return Err("État initial hors limites".into());
            }
            state.push(initial);
            (
                Op::Bounded { start, low, high },
                if external { 2 } else { 1 },
            )
        }
        "FirstOrderHold" => (
            Op::LinearHold {
                previous: None,
                initial: num("InitialOutput", 0.)?,
                slope: 0.,
                stride: 1,
            },
            1,
        ),
        "TransportDelay" => {
            let delay = num("DelayTime", 1.)?;
            if delay == 0. {
                (Op::Gain(1.), 1)
            } else if delay < step {
                return Err("Retard positif au moins égal au pas requis".into());
            } else {
                (
                    Op::Transport {
                        delay,
                        initial: num("InitialOutput", 0.)?,
                        history: VecDeque::new(),
                    },
                    1,
                )
            }
        }
        "Backlash" => {
            let half = num("BacklashWidth", 1.)? / 2.;
            if half < 0. {
                return Err("Largeur de jeu négative".into());
            }
            (
                Op::Backlash {
                    half,
                    last: num("InitialOutput", 0.)?,
                },
                1,
            )
        }
        "FromWorkspace" => {
            let key = format!("Signal:{}", signal_name(b));
            let raw = bindings[&key]
                .as_str()
                .ok_or_else(|| format!("Série temporelle requise · {key}"))?;
            let s = operators::Signal::workspace(
                raw,
                prop("Interpolate") != Some("off"),
                prop("OutputAfterFinalValue").unwrap_or("Extrapolation"),
            )?;
            (
                if discrete {
                    Op::SampledSource(s, stride, 0.)
                } else {
                    Op::Signal(s)
                },
                0,
            )
        }
        "RateLimiter" => {
            let rising = num("RisingSlewLimit", 1.)?;
            let falling = num("FallingSlewLimit", -1.)?;
            if rising < 0. || falling > 0. {
                return Err("Limites de pente incohérentes".into());
            }
            (
                Op::Slew {
                    rising,
                    falling,
                    previous: None,
                },
                1,
            )
        }
        "Relay" => {
            let threshold = |key| match prop(key) {
                Some("eps") => Ok(f64::EPSILON),
                _ => num(key, f64::EPSILON),
            };
            let on = threshold("OnSwitchValue")?;
            let off = threshold("OffSwitchValue")?;
            if off > on {
                return Err("Seuils de relais inversés".into());
            }
            (
                Op::Relay {
                    locate: match prop("ZeroCross") {
                        None | Some("on") => true,
                        Some("off") => false,
                        _ => return Err("ZeroCross attend on ou off".into()),
                    },
                    on,
                    off,
                    low: num("OffOutputValue", 0.)?,
                    high: num("OnOutputValue", 1.)?,
                    active: false,
                },
                1,
            )
        }
        k if k.starts_with("Detect") => (
            Op::Detector(events::Detector::parse(k, p, bindings, stride)?),
            1,
        ),
        "StateMachine" => (Op::Machine(machine::Machine::parse(b)?), 1),
        "Inport" if !matches!(num("PortDimensions", -1.)?, -1. | 1.) => {
            let n = num("PortDimensions", -1.)?;
            if !(2. ..=64.).contains(&n) || n.fract() != 0. {
                return Err("Vecteur de 2 à 64 composantes attendu".into());
            }
            let values = (1..=n as usize)
                .map(|i| {
                    let k = format!("In:{name}[{i}]");
                    bindings[&k]
                        .as_f64()
                        .ok_or_else(|| format!("Renseignez {k}"))
                })
                .collect::<Result<Vec<_>>>()?;
            (Op::Vector(values), 0)
        }
        "Selector" => {
            let ids = vector(prop("Indices").unwrap_or("[1]"))?;
            let width = num("InputPortWidth", -1.)?;
            if prop("IndexOptions").is_some_and(|s| s != "Index vector (dialog)")
                || prop("IndexMode").is_some_and(|s| s != "One-based")
                || ids.len() != 1
                || !(1. ..=64.).contains(&ids[0])
                || ids[0].fract() != 0.
                || (width != -1. && (!(1. ..=64.).contains(&width) || width.fract() != 0.))
            {
                return Err("Selector attend un indice scalaire à partir de 1".into());
            }
            (Op::Select(ids[0] as usize - 1, width as usize), 1)
        }
        "DigitalClock" => (Op::DigitalClock(stride, 0.), 0),
        "Reference" if prop("SourceBlock") == Some("SignalEditorBlockLib/Signal Editor") => {
            if prop("IsBus") == Some("on")
                || prop("OutputAfterFinalValue").is_some_and(|s| s != "Holding final value")
            {
                return Err("Signal scalaire avec maintien de la dernière valeur attendu".into());
            }
            let key = format!("Signal:{name}");
            let signal = bindings[&key].as_str().ok_or_else(|| {
                format!("Fournissez les points temps:valeur pour {key} (scénario externe)")
            })?;
            (
                Op::Signal(operators::Signal::parse(
                    signal,
                    prop("Interpolate") != Some("off"),
                )?),
                0,
            )
        }
        "Stop" => (Op::Stop, 1),
        "UniformRandomNumber" => {
            let (lo, hi) = (num("Minimum", -1.)?, num("Maximum", 1.)?);
            if lo != hi {
                return Err("Bruit aléatoire non pris en charge. Pour une étude sans bruit, fixez les bornes à zéro.".into());
            }
            (Op::Constant(lo), 0)
        }
        "Delay" => {
            let length = num("DelayLength", 1.)?;
            if !(0. ..=1024.).contains(&length) || length.fract() != 0. {
                return Err("Retard entier de 0 à 1024 échantillons attendu".into());
            }
            let pins = match prop("DelayLengthSource").unwrap_or("Dialog") {
                "Dialog" => 1,
                "Input port" => 2,
                _ => return Err("Source de retard non gérée".into()),
            };
            (
                Op::Delay(
                    VecDeque::from(vec![num("InitialCondition", 0.)?; length as usize]),
                    stride,
                    0.,
                ),
                pins,
            )
        }
        _ if limited && !discrete => {
            let controller = prop("Controller").unwrap_or("PID");
            if !(controller == "PI" || controller == "PID" && num("D", 0.)? == 0.)
                || [
                    ("Form", "Parallel"),
                    ("ExternalReset", "none"),
                    ("TrackingMode", "off"),
                    ("SatLimitsSource", "internal"),
                ]
                .iter()
                .any(|(k, v)| prop(k).is_some_and(|s| s != *v))
            {
                return Err("PI continu parallèle à limites internes attendu".into());
            }
            let low = num("LowerSaturationLimit", -1.)?;
            let high = num("UpperSaturationLimit", 1.)?;
            let (state_low, state_high) = if prop("LimitIntegrator") == Some("on") {
                (
                    num("LowerIntegratorSaturationLimit", f64::NEG_INFINITY)?,
                    num("UpperIntegratorSaturationLimit", f64::INFINITY)?,
                )
            } else {
                (f64::NEG_INFINITY, f64::INFINITY)
            };
            let initial = num("InitialConditionForIntegrator", 0.)?;
            if low >= high
                || state_low >= state_high
                || !(state_low..=state_high).contains(&initial)
            {
                return Err("Bornes du PI invalides".into());
            }
            let feedback = match prop("AntiWindupMode").unwrap_or("none") {
                "none" => Some(0.),
                "clamping" => None,
                "back-calculation" => Some(num("Kb", 1.)?),
                _ => return Err("Méthode anti-saturation non prise en charge".into()),
            };
            let start = state.len();
            state.push(initial);
            (
                Op::ContinuousPi {
                    start,
                    kp: num("P", 1.)?,
                    ki: num("I", 0.)?,
                    low,
                    high,
                    feedback,
                    state_low,
                    state_high,
                },
                1,
            )
        }
        _ if limited => {
            if !discrete
                || prop("Controller") != Some("PI")
                || theta("IntegratorMethod")? != 0.
                || [
                    ("Form", "Parallel"),
                    ("UseKiTs", "off"),
                    ("TrackingMode", "off"),
                    ("LimitIntegrator", "off"),
                    ("UseExternalTs", "off"),
                    ("SatLimitsSource", "internal"),
                ]
                .iter()
                .any(|(k, v)| prop(k).is_some_and(|s| s != *v))
            {
                return Err("Limitation disponible pour PI discret parallèle à Euler avant".into());
            }
            let pins = match prop("ExternalReset").unwrap_or("none") {
                "none" => 1,
                "level" => 2,
                _ => return Err("Réinitialisation par niveau attendue".into()),
            };
            let lower = num("LowerSaturationLimit", -1.)?;
            let upper = num("UpperSaturationLimit", 1.)?;
            if lower >= upper {
                return Err("Bornes du PI invalides".into());
            }
            let feedback = match prop("AntiWindupMode").unwrap_or("none") {
                "none" => Some(0.),
                "clamping" => None,
                "back-calculation" => Some(num("Kb", 1.)?),
                _ => return Err("Méthode anti-saturation non prise en charge".into()),
            };
            let start = state.len();
            let initial = num("InitialConditionForIntegrator", 0.)?;
            state.push(initial);
            (
                Op::Limited(LimitedPi {
                    start,
                    initial,
                    lower,
                    upper,
                    period,
                    stride,
                    held: 0.,
                    kp: num("P", 1.)?,
                    ki: num("I", 0.)?,
                    feedback,
                }),
                pins,
            )
        }
        "Trigonometry"
        | "Math"
        | "Sqrt"
        | "Fcn"
        | "Product"
        | "Abs"
        | "Signum"
        | "MinMax"
        | "SaturationDynamic"
        | "DeadZoneDynamic"
        | "Switch"
        | "RelationalOperator"
        | "CompareToZero"
        | "IntervalTest"
        | "IntervalTestDynamic"
        | "WrapToZero"
        | "CoulombFriction"
        | "Polynomial"
        | "Polyval"
        | "CompareToConstant"
        | "Logic"
        | "Bias"
        | "Quantizer"
        | "Rounding"
        | "Lookup_n-D" => {
            let (formula, pins) = Formula::parse(kind, p, bindings)?;
            (Op::Formula(formula), pins)
        }
        "Inport" => (
            Op::Constant(bindings[format!("In:{name}")].as_f64().unwrap_or(input)),
            0,
        ),
        "DiscretePulseGenerator" | "PulseGenerator" => {
            (Op::Pulse(Pulse::parse(p, bindings, step)?), 0)
        }
        "Ramp" => (
            Op::Ramp(
                num("start", 0.)?,
                num("slope", 1.)?,
                num("InitialOutput", 0.)?,
            ),
            0,
        ),
        "Constant" if prop("Value").is_some_and(|v| v.trim().starts_with('[')) => {
            let values = coefficients(prop("Value").unwrap(), bindings)?;
            match values.as_slice() {
                [x] => (Op::Constant(*x), 0),
                [] => return Err("Constante vide".into()),
                _ => (Op::Vector(values), 0),
            }
        }
        "Constant" => (Op::Constant(num("Value", 1.)?), 0),
        "Clock" => (Op::Clock, 0),
        "Step" => (
            Op::Step(
                {
                    let t = num("Time", 1.)?;
                    if discrete {
                        // Form the time from the integer base tick, as the
                        // scheduler does. 24 * 0.05 is just above 120 * 0.01.
                        let hit = ((t - phase) / period - 1e-10).ceil().max(0.);
                        (offset as f64 + hit * stride as f64) * step
                    } else {
                        t
                    }
                },
                num("Before", 0.)?,
                num("After", 1.)?,
            ),
            0,
        ),
        "SignalGenerator" => {
            let omega = num("Frequency", 1.)?
                * match prop("Units").unwrap_or("rad/sec") {
                    "rad/sec" => 1.,
                    "Hertz" => std::f64::consts::TAU,
                    _ => return Err("Unité de fréquence inconnue".into()),
                };
            let gain = num("Amplitude", 1.)?;
            if !omega.is_finite() || omega <= 0. {
                return Err("Fréquence positive attendue".into());
            }
            let op = match prop("WaveForm").unwrap_or("sine") {
                "sine" => Op::Sine(gain, omega, 0., 0.),
                "square" => Op::Square(gain, std::f64::consts::PI / omega),
                _ => return Err("Générateur sinusoïdal ou carré attendu".into()),
            };
            (op, 0)
        }
        "Sin" | "SineWave" => (
            Op::Sine(
                num("Amplitude", 1.)?,
                num("Frequency", 1.)?,
                num("Phase", 0.)?,
                num("Bias", 0.)?,
            ),
            0,
        ),
        "DeadZone" => {
            let lo = num("LowerValue", -0.5)?;
            let hi = num("UpperValue", 0.5)?;
            if lo > hi {
                return Err("Seuils de zone morte inversés".into());
            }
            (Op::DeadZone(lo, hi), 1)
        }
        "Saturate" => {
            let lo = num("LowerLimit", -0.5)?;
            let hi = num("UpperLimit", 0.5)?;
            if lo > hi {
                return Err("Limites de saturation inversées".into());
            }
            (Op::Saturate(lo, hi), 1)
        }
        "AveragedHBridge" | "AveragedBuck" => {
            let bus = num("DCBus", 24.)?;
            if !bus.is_finite() || bus <= 0. {
                return Err("Tension de bus positive attendue".into());
            }
            (
                Op::Converter(bus, if kind == "AveragedBuck" { 0. } else { -1. }),
                1,
            )
        }
        "PWMBridge" | "PWMBuck" => (
            Op::Pwm(drives::Pwm::new(
                num("DCBus", 24.)?,
                num("SwitchingFrequency", 10.)?,
                step,
                kind == "PWMBridge",
            )?),
            1,
        ),
        "PMSM" => (
            Op::Motor(drives::Motor::new(
                num,
                prop("MotorOutput").unwrap_or("speed"),
                state,
            )?),
            3,
        ),
        "DCMotor" | "LoadedDCMotor" => {
            let r = num("ArmatureR", 1.)?;
            let l = num("ArmatureL", 0.1)?;
            let j = num("Inertia", 0.01)?;
            let k = num("MotorK", 0.1)?;
            let f = num("Friction", 0.01)?;
            let x0 = [num("InitialCurrent", 0.)?, num("InitialSpeed", 0.)?];
            if [r, l, j, k].iter().any(|&v| v <= 0. || !v.is_finite())
                || f < 0.
                || !f.is_finite()
                || x0.iter().any(|v| !v.is_finite())
            {
                return Err("Paramètres du moteur CC invalides".into());
            }
            // SI, x = [armature current, angular velocity].
            let loaded = kind == "LoadedDCMotor";
            let output = match prop("MotorOutput").unwrap_or("speed") {
                "current" => [1., 0.],
                "speed" => [0., 1.],
                "torque" if loaded => [k, 0.],
                "backEmf" if loaded => [0., k],
                _ => return Err("Sortie moteur inconnue".into()),
            };
            let a = [[-r / l, -k / l], [k / j, -f / j]];
            let sys = State::from_matrices(
                Matrix::new(2, 2, |i, j| a[i][j])?,
                Matrix::new(2, 1, |i, _| if i == 0 { 1. / l } else { 0. })?,
                Matrix::new(1, 2, |_, i| output[i])?,
                0.,
            )?;
            let start = state.len();
            state.extend(x0);
            (
                Op::Dynamic {
                    sys,
                    start,
                    stride: 0,
                    held: 0.,
                    load: loaded.then_some(1. / j),
                },
                if loaded { 2 } else { 1 },
            )
        }
        "Gain" => (Op::Gain(num("Gain", 1.)?), 1),
        "UnaryMinus" => (Op::Gain(-1.), 1),
        "Sum" | "Add" => {
            let signs = prop("Inputs").unwrap_or("++").trim();
            let weights = if let Ok(n) = signs.parse::<usize>() {
                if !(1..=32).contains(&n) {
                    return Err("Somme de 1 à 32 entrées scalaires attendue".into());
                }
                vec![1.; n]
            } else {
                signs
                    .chars()
                    .filter(|&c| c != '|')
                    .map(|c| match c {
                        '+' => Ok(1.),
                        '-' => Ok(-1.),
                        _ => Err("Signes + et − attendus"),
                    })
                    .collect::<std::result::Result<Vec<_>, _>>()?
            };
            let n = weights.len();
            if !(1..=32).contains(&n) {
                return Err("Nombre d’entrées invalide".into());
            }
            (Op::Sum(weights), n)
        }
        "StateSpace"
        | "DiscreteStateSpace"
        | "Integrator"
        | "ContinuousLTI"
        | "ZeroPole"
        | "DiscreteZeroPole"
        | "TransferFcn"
        | "DiscreteTransferFcn"
        | "DiscreteFilter"
        | "UnitDelay"
        | "ZeroOrderHold"
        | "DiscreteDerivative"
        | "DiscreteIntegrator"
        | "PIDController"
        | "DiscretePIDController"
        | "PID" => {
            let start = state.len();
            let tf = |a, b| Transfer::new(a, b).map(State::companion);
            let sys = match kind {
                "DiscreteFilter" => discrete_filter(p, bindings)?,
                "StateSpace" | "DiscreteStateSpace" => State::from_matrices(
                    state_matrix(prop("A").unwrap_or("1"), bindings)?,
                    state_matrix(prop("B").unwrap_or("1"), bindings)?,
                    state_matrix(prop("C").unwrap_or("1"), bindings)?,
                    num("D", 0.)?,
                )?,
                "ContinuousLTI" => {
                    State::companion(transfer_expression(prop("sys").unwrap_or(""), bindings)?)
                }
                "ZeroPole" | "DiscreteZeroPole" => {
                    if kind == "ZeroPole" && discrete {
                        return Err("Zero-Pole continu attendu".into());
                    }
                    State::companion(zero_pole(
                        prop("Zeros").unwrap_or("[1]"),
                        prop("Poles").unwrap_or(if discrete { "[0 0.5]" } else { "[0 -1]" }),
                        prop("Gain").unwrap_or("1"),
                        bindings,
                    )?)
                }
                "Integrator" => tf(vec![1.], vec![1., 0.])?,
                "UnitDelay" => tf(vec![1.], vec![1., 0.])?,
                "ZeroOrderHold" => tf(vec![1.], vec![1.])?,
                "DiscreteDerivative" => {
                    let k = num("gainval", 1.)? / period;
                    tf(vec![k, -k], vec![1., 0.])?
                }
                "DiscreteIntegrator" => {
                    let k = num("gainval", 1.)? * period;
                    let fraction = theta("IntegratorMethod")?;
                    State::from_matrices(
                        Matrix::scalar(1.),
                        Matrix::scalar(k),
                        Matrix::scalar(1.),
                        fraction * k,
                    )?
                }
                "PIDController" | "DiscretePIDController" | "PID" => {
                    if prop("Form").is_some_and(|s| s != "Parallel")
                        || num("InitialConditionForIntegrator", 0.)? != 0.
                        || num("InitialConditionForFilter", 0.)? != 0.
                    {
                        return Err("PID parallèle à états initiaux nuls attendu".into());
                    }
                    let controller = prop("Controller").unwrap_or("PID");
                    if !matches!(controller, "P" | "I" | "PI" | "PD" | "PID") {
                        return Err("Type PID non pris en charge".into());
                    }
                    let coefficient = |key: &str, default| {
                        if controller.contains(key) {
                            num(key, default)
                        } else {
                            Ok(0.)
                        }
                    };
                    let n = num("N", 100.)?;
                    if n <= 0. {
                        return Err("Coefficient de filtre N positif attendu".into());
                    }
                    let (p, i, d) = (
                        coefficient("P", 1.)?,
                        coefficient("I", 0.)?,
                        coefficient("D", 0.)?,
                    );
                    if discrete {
                        State::sampled_pid(
                            p,
                            i,
                            d,
                            n,
                            period,
                            theta("IntegratorMethod")?,
                            theta("FilterMethod")?,
                        )
                    } else {
                        let (a, b) = linear::pid(p, i, d, 1. / n, 0.)?;
                        tf(linear::trim(a), linear::trim(b))?
                    }
                }
                _ => tf(
                    coefficients(prop("Numerator").unwrap_or("[1]"), bindings)?,
                    coefficients(prop("Denominator").unwrap_or("[1 1]"), bindings)?,
                )?,
            };
            let n = sys.order();
            let initial = prop("InitialCondition")
                .or_else(|| prop("InitialStates"))
                .or_else(|| prop("X0"))
                .unwrap_or("0");
            let initial = if matches!(kind, "StateSpace" | "DiscreteStateSpace" | "DiscreteFilter")
            {
                let m = state_matrix(initial, bindings)?;
                if m.cols.min(m.rows) != 1 {
                    return Err("Vecteur initial attendu".into());
                }
                m.real_data()?
            } else if initial.trim().starts_with('[') {
                vector(&initial.replace(';', " "))?
            } else {
                vec![scalar(initial, bindings)?]
            };
            if initial.len() != 1 && initial.len() != n {
                return Err("Dimension de l’état initial incorrecte".into());
            }
            for i in 0..n {
                state.push(initial[if initial.len() == 1 { 0 } else { i }])
            }
            if let Some(ports) = ports.filter(|p| p.count > 1) {
                ports.check_width(n)?;
                let count = ports.count;
                (
                    Op::Filter(Box::new(filter::Filter::new(
                        ports,
                        stride,
                        start,
                        sys,
                        &state[start..],
                    ))),
                    count,
                )
            } else {
                (
                    Op::Dynamic {
                        sys,
                        start,
                        stride,
                        held: 0.,
                        load: None,
                    },
                    1,
                )
            }
        }
        "Scope" | "ToWorkspace" | "Outport" => {
            let count = prop("NumInputPorts")
                .unwrap_or("1")
                .parse::<usize>()
                .map_err(|_| "Nombre de ports Scope invalide")?;
            if !(1..=16).contains(&count) {
                return Err("Scope limité à 16 ports".into());
            }
            (Op::Sink, count)
        }
        "Terminator" => (Op::Sink, 1),
        _ => return Err(format!("Bloc {kind} non pris en charge par le simulateur")),
    };
    let log_stride = if kind == "ToWorkspace" {
        let factor = prop("Decimation")
            .unwrap_or("1")
            .parse::<usize>()
            .ok()
            .filter(|v| (1..=20001).contains(v))
            .ok_or("Décimation incorrecte")?;
        stride.max(1).saturating_mul(factor).min(20001)
    } else {
        1
    };
    let clock = clocks::Clock::classify(
        &op,
        sample,
        stride,
        b["conditionId"].is_null() && b["type"] != "RateTransition",
    );
    Ok(Block {
        offset,
        clock,
        log_stride,
        op,
        inputs: vec![usize::MAX; n],
        name,
    })
}
