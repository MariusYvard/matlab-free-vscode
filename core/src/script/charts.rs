use super::*;

fn finite(m: &M) -> Result<Vec<f64>> {
    if m.data.iter().any(|z| !z.is_finite()) {
        return Err("Valeurs finies attendues".into());
    }
    m.real_data()
}

impl Parser<'_> {
    pub(super) fn chart(&mut self, cmd: &str, mut args: Vec<V>) -> Result<()> {
        for arg in &mut args {
            arg.as_char_option();
        }
        if cmd == "subplot" && args.len() == 3 {
            let mut d = [0; 3];
            for (slot, arg) in d.iter_mut().zip(args) {
                *slot = matrix::count(arg.number()?)?
            }
            if d[0] > 8 || d[1] > 8 || d[0] * d[1] > 8 || d[2] > d[0] * d[1] {
                return Err("Grille ou emplacement invalide (8 maximum)".into());
            }
            if self.layout.is_some_and(|prev| prev[..2] != d[..2]) {
                return Err("Une grille par exécution".into());
            }
            self.layout = Some(d);
            return Ok(());
        }
        if matches!(cmd, "title" | "xlabel" | "ylabel" | "zlabel") && args.len() == 1 {
            let plot = self
                .plots
                .last_mut()
                .ok_or("Tracez une figure avant de la légender")?;
            plot.meta[cmd] = json!(args[0].text()?);
            return Ok(());
        }
        let style = if matches!(cmd, "plot" | "plot3" | "stairs" | "stem" | "errorbar")
            && matches!(args.last(), Some(V::Text(_)))
        {
            let style = args.pop().unwrap().text()?.to_string();
            if !style.chars().all(|c| "rgbcmykw-:.".contains(c)) {
                return Err("Style de ligne non pris en charge".into());
            }
            style
        } else {
            String::new()
        };
        let mut coordinates = Vec::new();
        let mut p = match (cmd, args.len()) {
            ("quiver", 2 | 4) => {
                let a = args
                    .into_iter()
                    .map(V::matrix)
                    .collect::<Result<Vec<_>>>()?;
                let i = a.len() - 2;
                crate::figures::quiver(
                    (i > 0).then_some(&a[0]),
                    (i > 0).then_some(&a[1]),
                    &a[i],
                    &a[i + 1],
                )
                .ok_or("Champ 2D incompatible ou supérieur à 4096 vecteurs")?
            }
            ("errorbar", 2..=4) => {
                let mut values = args
                    .into_iter()
                    .map(|v| {
                        let m = v.matrix()?;
                        if m.rows.min(m.cols) != 1 || m.data.len() > 20000 {
                            return Err("Vecteurs de 20 000 points maximum attendus".into());
                        }
                        finite(&m)
                    })
                    .collect::<Result<Vec<_>>>()?;
                let x = if values.len() == 2 {
                    (1..=values[0].len()).map(|i| i as f64).collect()
                } else {
                    values.remove(0)
                };
                let y = values.remove(0);
                if x.len() != y.len() {
                    return Err("X et Y de même longueur attendus".into());
                }
                let bars = crate::figures::intervals(&y, &values[0], values.last().unwrap())?;
                json!({"kind":"plot","x":x,"y":y,"intervals":bars,"marker":"o"})
            }
            ("plot3" | "scatter3", 3) => {
                let (x, y, z) = (
                    args.remove(0).matrix()?,
                    args.remove(0).matrix()?,
                    args.remove(0).matrix()?,
                );
                if x.data.len() != y.data.len()
                    || x.data.len() != z.data.len()
                    || [&x, &y, &z].iter().any(|m| m.rows.min(m.cols) != 1)
                {
                    return Err("Trois vecteurs de même longueur attendus".into());
                }
                if x.data.len() > 32_768 {
                    return Err(format!("{cmd} : maximum de 32 768 points par tracé"));
                }
                coordinates = vec![finite(&x)?, finite(&y)?, finite(&z)?];
                json!({"kind":cmd})
            }
            ("histogram", 1 | 2) => {
                let m = args.remove(0).matrix()?;
                let data = finite(&m)?;
                let bins = if args.is_empty() {
                    (data.len() as f64).sqrt().ceil() as usize
                } else {
                    matrix::count(args.remove(0).number()?)?
                };
                if bins > 1024 {
                    return Err("1024 classes maximum".into());
                }
                let lo = data.iter().copied().fold(f64::INFINITY, f64::min);
                let hi = data.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let width = if hi == lo {
                    1.
                } else {
                    (hi - lo) / bins as f64
                };
                if !width.is_finite() || width == 0. {
                    return Err("Intervalle invalide".into());
                }
                let mut counts = vec![0; bins];
                for v in data {
                    counts[(((v - lo) / width) as usize).min(bins - 1)] += 1
                }
                let centers: Vec<_> = (0..bins).map(|k| lo + (k as f64 + 0.5) * width).collect();
                json!({"kind":cmd,"x":centers,"y":counts})
            }
            ("plot" | "bar" | "area" | "stairs" | "stem", 1 | 2) | ("scatter", 2) => {
                let y = args.pop().unwrap().matrix()?;
                let x = if args.is_empty() {
                    M::new(1, y.data.len(), |_, j| (j + 1) as f64)?
                } else {
                    args.remove(0).matrix()?
                };
                if x.data.len() != y.data.len()
                    || x.data.len() > 20000
                    || x.rows.min(x.cols) != 1
                    || y.rows.min(y.cols) != 1
                {
                    return Err(
                        "Deux vecteurs de même longueur attendus (20 000 points maximum)".into(),
                    );
                }
                coordinates = vec![finite(&x)?, finite(&y)?];
                json!({"kind":cmd})
            }
            ("surf" | "mesh" | "imagesc" | "heatmap" | "contour", 1 | 3) => {
                let z = args.pop().unwrap().matrix()?;
                let (r, c) = (z.rows, z.cols);
                if matches!(cmd, "mesh" | "surf") {
                    if r < 2 || c < 2 || r * c > 32_768 {
                        return Err("Grille de 2 × 2 à 32 768 points attendue".into());
                    }
                } else if r < 2 || c < 2 || r * c > 10000 {
                    return Err("Grille de 2 × 2 à 10 000 points attendue".into());
                }
                let mut coord = |is_x: bool| -> Result<Vec<f64>> {
                    if args.is_empty() {
                        return Ok((0..r * c)
                            .map(|k| (if is_x { k / r } else { k % r }) as f64 + 1.)
                            .collect());
                    }
                    let m = args.remove(0).matrix()?;
                    let data = finite(&m)?;
                    if (m.rows, m.cols) == (r, c) {
                        return Ok(data);
                    }
                    if m.rows.min(m.cols) != 1 || data.len() != if is_x { c } else { r } {
                        return Err("Axes incompatibles avec Z".into());
                    }
                    Ok((0..r * c)
                        .map(|k| data[if is_x { k / r } else { k % r }])
                        .collect())
                };
                coordinates = vec![coord(true)?, coord(false)?, finite(&z)?];
                json!({"kind":cmd,"rows":r,"cols":c})
            }
            _ => return Err(format!("Signature incorrecte pour {cmd}")),
        };
        for (key, column) in ["x", "y", "z"].into_iter().zip(&coordinates) {
            p[key] = column.len().into();
        }
        if !style.is_empty() {
            p["style"] = json!(style)
        }
        if let Some(layout) = self.layout {
            p["layout"] = json!(layout);
            self.plots.retain(|prev| prev.meta["layout"] != p["layout"])
        }
        if self.plots.len() >= 8 {
            return Err("Huit figures maximum".into());
        }
        self.plots.push(crate::plot_frame::Plot {
            meta: p,
            coordinates,
        });
        Ok(())
    }
}
