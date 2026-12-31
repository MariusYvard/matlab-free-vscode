//! Bounded character output. Matrix elements are consumed in storage order.
use super::{Result, M, MAX, V};
use std::{iter::Peekable, str::Chars};

struct Field {
    kind: char,
    width: usize,
    digits: Option<usize>,
    left: bool,
    plus: bool,
    zero: bool,
    blank: bool,
}

fn count(src: &mut Peekable<Chars<'_>>, limit: usize) -> Result<usize> {
    let mut n = 0;
    while let Some(d) = src.peek().and_then(|c| c.to_digit(10)) {
        n = n * 10 + d as usize;
        if n > limit {
            return Err("Largeur ou précision hors limite".into());
        }
        src.next();
    }
    Ok(n)
}

fn field(src: &mut Peekable<Chars<'_>>) -> Result<Field> {
    let (mut left, mut plus, mut zero, mut blank) = (false, false, false, false);
    loop {
        match src.peek() {
            Some('-') => left = true,
            Some('+') => plus = true,
            Some('0') => zero = true,
            Some(' ') => blank = true,
            _ => break,
        }
        src.next();
    }
    let width = count(src, 4096)?;
    let digits = if src.next_if_eq(&'.').is_some() {
        Some(count(src, 16)?)
    } else {
        None
    };
    let kind = src.next().ok_or("Format incomplet")?;
    Ok(Field {
        kind,
        width,
        digits,
        left,
        plus,
        zero,
        blank,
    })
}

fn matrix(x: &V) -> Result<&M> {
    match x {
        V::Num(m) | V::Tensor(_, m) => Ok(m),
        V::Integer(_, v) => matrix(v),
        _ => Err("Valeur numérique attendue".into()),
    }
}

fn compact(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

fn real(x: f64, kind: char, digits: Option<usize>) -> Result<String> {
    if !matches!(kind, 'd' | 'i' | 'u' | 'f' | 'F' | 'e' | 'E' | 'g' | 'G') {
        return Err("Format numérique non pris en charge".into());
    }
    if x.is_nan() {
        return Ok("NaN".into());
    }
    if x.is_infinite() {
        return Ok(if x < 0. { "-Inf" } else { "Inf" }.into());
    }
    let n = digits.unwrap_or(6);
    if matches!(kind, 'd' | 'i' | 'u') {
        if digits.is_some() || x.fract() != 0. || (kind == 'u' && x < 0.) {
            return Err("Entier attendu".into());
        }
        return Ok(format!("{:.0}", x + 0.));
    }
    if matches!(kind, 'f' | 'F') {
        return Ok(format!("{x:.n$}"));
    }
    let general = matches!(kind, 'g' | 'G');
    let after = if general { n.saturating_sub(1) } else { n };
    let value = format!("{x:.after$e}");
    let (mantissa, power) = value.split_once('e').ok_or("Exposant attendu")?;
    let exp = power.parse::<i32>().map_err(|_| "Exposant invalide")?;
    if general && (-4..=after as i32).contains(&exp) {
        let fraction = (after as i32 - exp) as usize;
        return Ok(compact(&format!("{x:.fraction$}")).to_owned());
    }
    let mantissa = if general { compact(mantissa) } else { mantissa };
    let e = if kind.is_uppercase() { 'E' } else { 'e' };
    Ok(format!("{mantissa}{e}{exp:+03}"))
}

fn pad(out: &mut String, f: &Field, s: &str) -> Result<()> {
    let negative = f.kind != 's' && s.starts_with('-');
    let plus = f.kind != 's' && !negative && (f.plus || f.blank);
    let padding = f
        .width
        .saturating_sub(s.encode_utf16().count() + usize::from(plus));
    if out.len() + s.len() + padding + usize::from(plus) > 2 * MAX {
        return Err("Texte trop long".into());
    }
    let zeros = f.zero && !f.left && f.kind != 's';
    if !f.left && !zeros {
        out.extend(std::iter::repeat_n(' ', padding));
    }
    if plus {
        out.push(if f.plus { '+' } else { ' ' });
    }
    if zeros {
        if negative {
            out.push('-');
        }
        out.extend(std::iter::repeat_n('0', padding));
    }
    out.push_str(if negative && zeros { &s[1..] } else { s });
    if f.left {
        out.extend(std::iter::repeat_n(' ', padding));
    }
    Ok(())
}

pub(super) fn printf(fmt: &str, mut args: &[V]) -> Result<V> {
    let mut out = String::new();
    let mut index = 0;
    let mut budget = 8 * MAX;
    if !args.is_empty()
        && args
            .iter()
            .all(|v| matches!(v, V::Empty | V::EmptyRow | V::Vacant(..)))
    {
        return Ok(V::Text(out));
    }
    loop {
        budget = budget.checked_sub(fmt.len()).ok_or("Format trop long")?;
        let mut chars = fmt.chars().peekable();
        let mut consumed = false;
        while let Some(c) = chars.next() {
            match c {
                '\\' => out.push(match chars.next() {
                    Some('n') => '\n',
                    Some('t') => '\t',
                    Some('r') => '\r',
                    Some('\\') => '\\',
                    _ => return Err("Échappement non pris en charge".into()),
                }),
                '%' if chars.next_if_eq(&'%').is_some() => out.push('%'),
                '%' => {
                    let f = field(&mut chars)?;
                    let arg = args.first().ok_or("Valeur manquante pour sprintf")?;
                    if f.kind == 's' && f.digits.is_none() && index == 0 {
                        pad(&mut out, &f, arg.text()?)?;
                    } else {
                        let data = &matrix(arg)?.data;
                        let z = data.get(index).ok_or("Nombre attendu")?;
                        if z.im != 0. {
                            return Err("Nombre réel attendu".into());
                        }
                        pad(&mut out, &f, &real(z.re, f.kind, f.digits)?)?;
                        index += 1;
                        if index == data.len() {
                            index = 0;
                        }
                    }
                    if index == 0 {
                        args = &args[1..];
                    }
                    consumed = true;
                }
                _ => out.push(c),
            }
            if out.len() > 2 * MAX {
                return Err("Texte trop long".into());
            }
        }
        if args.is_empty() {
            return Ok(V::Text(out));
        }
        if !consumed {
            return Err("Format sans conversion".into());
        }
    }
}

pub(super) fn num2str(args: &[V]) -> Result<V> {
    let [x, options @ ..] = args else {
        return Err("Valeur attendue".into());
    };
    if options.len() > 1 {
        return Err("Une précision ou un format attendu".into());
    }
    if matches!(x, V::Empty | V::EmptyRow | V::Vacant(..)) {
        return Ok(V::Text(String::new()));
    }
    let m = matrix(x)?;
    if m.rows != 1 || matches!(x, V::Tensor(..)) || m.complex() {
        return Err("num2str prend en charge les scalaires et vecteurs lignes réels".into());
    }
    if let [V::Text(fmt)] = options {
        let V::Text(s) = printf(fmt, &args[..1])? else {
            unreachable!()
        };
        return Ok(V::Text(s.trim().to_owned()));
    }
    let integral = options.is_empty()
        && m.data
            .iter()
            .all(|v| v.re.fract() == 0. && v.re.abs() < 1e16);
    let precision = if let [p] = options {
        let n = p.clone().number()?;
        if !(1.0..=16.).contains(&n) || n.fract() != 0. {
            return Err("Précision entière de 1 à 16 attendue".into());
        }
        n as usize
    } else {
        let max = m
            .data
            .iter()
            .map(|z| z.re.abs())
            .filter(|v| v.is_finite())
            .fold(1., f64::max);
        (5 + max.log10().floor() as usize).min(16)
    };
    let width = if integral {
        m.data
            .iter()
            .map(|z| format!("{:.0}", z.re + 0.).len())
            .max()
            .unwrap_or(1)
            + 2
    } else {
        precision + 7
    };
    let mut out = String::new();
    for z in m.data.iter() {
        let s = if integral {
            format!("{:.0}", z.re + 0.)
        } else {
            real(z.re, 'g', Some(precision))?
        };
        let spaces = if out.is_empty() {
            0
        } else {
            width.saturating_sub(s.len())
        };
        if out.len() + s.len() + spaces > 2 * MAX {
            return Err("Texte trop long".into());
        }
        out.extend(std::iter::repeat_n(' ', spaces));
        out.push_str(&s);
    }
    Ok(V::Text(out))
}

#[cfg(test)]
mod tests {
    use crate::Session;

    #[test]
    fn formatted_numbers_use_the_requested_precision_and_class() {
        let mut s = Session::default();
        let out=s.run("disp(num2str(pi));disp(num2str(2.220446049250313e-16));disp(num2str(1.2345,3));disp(num2str([1 2 3]));disp(num2str([1 2 3],'%02d'));disp(num2str(int32(-7)));").unwrap();
        assert_eq!(
            out["text"],
            "3.1416\n2.2204e-16\n1.23\n1  2  3\n010203\n-7\n"
        );
        let out=s.run("disp(sprintf('%+06.2f%%',-1.25));disp(sprintf('%5s:%-4s!','abc','x'));disp(sprintf('%.2e %.3G %g',0.001,12345,1.5));").unwrap();
        assert_eq!(out["text"], "-01.25%\n  abc:x   !\n1.00e-03 1.23E+04 1.5\n");
    }

    #[test]
    fn formatting_consumes_columns_and_repeats_until_the_last_argument() {
        let mut s = Session::default();
        let out=s.run("disp(sprintf('%d:%d;', [1 2; 3 4], 5, 6));disp(sprintf(\"%04d\",[1 2]));disp(num2str(0.003145,\"%.2g\"));").unwrap();
        assert_eq!(out["text"], "1:3;2:4;5:6;\n00010002\n0.0031\n");
    }

    #[test]
    fn labels_and_utf16_codes_are_character_vectors() {
        let mut s = Session::default();
        let out = s
            .run("disp(['f=' num2str(125) ' Hz']);assert(isequal(double('Aé😀'),[65 233 55357 56832]));")
            .unwrap();
        assert_eq!(out["text"], "f=125 Hz\n");
    }

    #[test]
    fn unsafe_or_unsupported_conversions_roll_back() {
        let mut s = Session::default();
        s.run("state=17;").unwrap();
        for expr in [
            "num2str([1;2])",
            "num2str(3,0)",
            "num2str(3,17)",
            "sprintf('%s',1)",
            "sprintf('%d',1.25)",
            "sprintf('%.17f',1)",
            "sprintf('%999999999d',1)",
            "sprintf('%%',1)",
            "sprintf('%4096d',1:500)",
        ] {
            assert!(s.run(&format!("state=99;v={expr};")).is_err(), "{expr}");
            assert_eq!(s.run("disp(state)").unwrap()["text"], "17\n");
        }
    }
}
