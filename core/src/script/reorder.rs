//! Column-major flips, circular shifts and permutations. Layout changes
//! operate on complete values, without conjugation or numeric conversion.
use super::{Result, V};

enum Edit {
    Reverse(usize),
    Roll(usize, usize),
}

struct Plan {
    edits: Vec<Edit>,
    order: Vec<usize>,
}

fn axis(x: f64) -> Result<usize> {
    if x < 1. || x.fract() != 0. {
        return Err("Dimension entière strictement positive attendue".into());
    }
    // A dimension beyond the rank is necessarily a singleton.
    Ok(x as usize - 1)
}

fn vector(arg: V) -> Result<Vec<f64>> {
    let v = arg.matrix()?;
    if v.rows.min(v.cols) != 1 || v.data.len() > 16 {
        return Err("Vecteur de 16 coefficients au maximum attendu".into());
    }
    v.real_data()
}

impl Plan {
    fn new(name: &str, dims: &mut Vec<usize>, mut args: Vec<V>) -> Result<Self> {
        let first = dims.iter().position(|&n| n != 1).unwrap_or(0);
        let mut edits = Vec::new();
        let mut order = Vec::new();
        match (name, args.len()) {
            ("flip", 0) => edits.push(Edit::Reverse(first)),
            ("flip", 1) => edits.push(Edit::Reverse(axis(args.remove(0).number()?)?)),
            ("flipud", 0) => edits.push(Edit::Reverse(0)),
            ("fliplr", 0) => edits.push(Edit::Reverse(1)),
            ("circshift", 1 | 2) => {
                let shifts = vector(args.remove(0))?;
                let start = if let Some(d) = args.pop() {
                    if shifts.len() != 1 {
                        return Err("Décalage scalaire attendu avec une dimension".into());
                    }
                    axis(d.number()?)?
                } else if shifts.len() == 1 {
                    first
                } else {
                    0
                };
                for (i, k) in shifts.into_iter().enumerate() {
                    if k.fract() != 0. {
                        return Err("Décalage entier attendu".into());
                    }
                    let dim = start + i;
                    if let Some(&n) = dims.get(dim).filter(|&&n| n > 1) {
                        let shift = k.rem_euclid(n as f64) as usize;
                        if shift != 0 {
                            edits.push(Edit::Roll(dim, shift));
                        }
                    }
                }
            }
            ("permute" | "ipermute", 1) => {
                let axes = vector(args.remove(0))?;
                if axes.len() < dims.len() {
                    return Err("Chaque axe du tableau doit figurer dans l’ordre".into());
                }
                let mut inverse = vec![usize::MAX; axes.len()];
                for (i, v) in axes.into_iter().enumerate() {
                    let j = axis(v)?;
                    if j >= inverse.len() || inverse[j] != usize::MAX {
                        return Err("Permutation invalide ou axe répété".into());
                    }
                    order.push(j);
                    inverse[j] = i;
                }
                if name == "ipermute" {
                    order = inverse;
                }
                dims.resize(order.len(), 1);
            }
            // Only containers come here. The imaging path handles numbers.
            ("rot90", 0 | 1) => {
                let turns = args.pop().map(V::number).transpose()?.unwrap_or(1.);
                if turns.fract() != 0. {
                    return Err("Nombre entier de quarts de tour attendu".into());
                }
                match turns.rem_euclid(4.) as u8 {
                    1 => {
                        edits.push(Edit::Reverse(1));
                        order = vec![1, 0];
                    }
                    2 => {
                        edits.push(Edit::Reverse(0));
                        edits.push(Edit::Reverse(1));
                    }
                    3 => {
                        edits.push(Edit::Reverse(0));
                        order = vec![1, 0];
                    }
                    _ => {}
                }
            }
            _ => return Err(format!("Arguments incorrects pour {name}")),
        }
        edits.retain(|e| match *e {
            Edit::Reverse(a) => dims.get(a).is_some_and(|&n| n > 1),
            Edit::Roll(..) => true,
        });
        if order.iter().copied().eq(0..order.len()) {
            order.clear();
        }
        Ok(Self { edits, order })
    }

    fn edit<T>(&self, values: &mut [T], dims: &[usize]) {
        if values.is_empty() {
            return;
        }
        for op in &self.edits {
            let axis = match *op {
                Edit::Reverse(a) | Edit::Roll(a, _) => a,
            };
            let stride = dims[..axis].iter().product::<usize>();
            let n = dims[axis];
            for group in values.chunks_exact_mut(stride * n) {
                match *op {
                    Edit::Roll(_, k) => group.rotate_right(k * stride),
                    Edit::Reverse(_) if stride == 1 => group.reverse(),
                    Edit::Reverse(_) => {
                        let (lo, hi) = group.split_at_mut(n / 2 * stride);
                        for (a, b) in lo
                            .chunks_exact_mut(stride)
                            .zip(hi.rchunks_exact_mut(stride))
                        {
                            a.swap_with_slice(b);
                        }
                    }
                }
            }
        }
    }

    fn permute<T: Clone>(&self, values: &[T], dims: &mut Vec<usize>) -> Vec<T> {
        // Increment the input offset with a mixed-radix counter. No division
        // in the inner loop and no index array proportional to the volume.
        let mut strides = [1; 16];
        for i in 1..dims.len() {
            strides[i] = strides[i - 1] * dims[i - 1];
        }
        let mut pos = [0; 16];
        let mut offset = 0;
        let mut output = Vec::with_capacity(values.len());
        while output.len() < values.len() {
            output.push(values[offset].clone());
            for &axis in &self.order {
                offset += strides[axis];
                pos[axis] += 1;
                if pos[axis] != dims[axis] {
                    break;
                }
                pos[axis] = 0;
                offset -= strides[axis] * dims[axis];
            }
        }
        *dims = self.order.iter().map(|&i| dims[i]).collect();
        output
    }

    fn containers<T: Clone>(&self, mut values: Vec<T>, dims: &mut Vec<usize>) -> Result<Vec<T>> {
        self.edit(&mut values, dims);
        if !self.order.is_empty() {
            if self.order[2..].iter().any(|&i| dims[i] != 1) {
                return Err("Cellules et structures limitées à deux dimensions".into());
            }
            values = self.permute(&values, dims);
        }
        Ok(values)
    }
}

pub(super) fn call(name: &str, mut args: Vec<V>, nout: usize) -> Result<Vec<V>> {
    if args.is_empty() || nout > 1 {
        return Err(format!("{name} attend un tableau et une seule sortie"));
    }
    let input = args.remove(0);
    let mut dims = input.dims();
    let plan = Plan::new(name, &mut dims, args)?;
    let result = match input {
        V::Num(mut m) | V::Tensor(_, mut m) => {
            if !plan.edits.is_empty() {
                plan.edit(m.data.as_mut_slice(), &dims);
            }
            if !plan.order.is_empty() {
                m.data = plan.permute(m.data.as_slice(), &mut dims).into();
            }
            V::shaped(dims, m)?
        }
        V::Cells(_, _, cells) => {
            let cells = plan.containers(cells, &mut dims)?;
            V::Cells(dims[0], dims[1], cells)
        }
        V::Records(_, _, rows) => {
            let rows = plan.containers(rows, &mut dims)?;
            V::Records(dims[0], dims[1], rows)
        }
        V::Empty | V::Record(_) => input,
        _ => return Err("Tableau dense, cellules ou structures attendus".into()),
    };
    Ok(vec![result])
}
