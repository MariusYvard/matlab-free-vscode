//! Ordered MATLAB switch clauses. The selector runs once. Only labels up to
//! the first match and the body of the selected clause are evaluated.
use super::{Parser, Result, V, Z};

enum Key<'a> {
    Number(Z),
    Text(&'a str),
    Missing,
    Object,
}

fn key(v: &V) -> Result<Key<'_>> {
    match v {
        V::Num(m) | V::Tensor(_, m) if m.data.len() == 1 => Ok(Key::Number(m.data[0])),
        V::Sparse(s) if (s.rows, s.cols) == (1, 1) => {
            Ok(Key::Number(s.val.first().copied().unwrap_or_default()))
        }
        V::Text(s) => Ok(Key::Text(s)),
        V::Strings(1, 1, items) => match &items[0] {
            V::Missing => Ok(Key::Missing),
            item => Ok(Key::Text(item.text()?)),
        },
        V::Missing => Ok(Key::Missing),
        v if v.object() && v.shape() == (1, 1) => Ok(Key::Object),
        _ => Err("switch/case attend un scalaire ou un vecteur de caractères".into()),
    }
}

impl Parser<'_> {
    fn case_matches(&mut self, selector: &V, target: &Key<'_>, label: &V) -> Result<bool> {
        let items = match label {
            V::Cells(_, _, items) => items.as_slice(),
            v => std::slice::from_ref(v),
        };
        for item in items {
            let matched = match (key(item)?, target) {
                (Key::Number(a), Key::Number(b)) => a == *b,
                (Key::Text(a), Key::Text(b)) => a == *b,
                (Key::Object, _) | (_, Key::Object) => {
                    // MATLAB dispatches case_expression == switch_expression.
                    let value = self.operator("==", vec![item.clone(), selector.clone()])?;
                    value.number()? != 0.
                }
                _ => false,
            };
            if matched {
                return Ok(true);
            }
        }
        Ok(false)
    }

    // Skip a body (or a label after a successful match) without invoking
    // functions or resolving project files. A(end) is not a block boundary.
    fn next_clause(&mut self, stop: usize) -> Result<usize> {
        let mut brackets = 0;
        while self.at < stop {
            match self.peek() {
                "" => break,
                "(" | "[" | "{" => brackets += 1,
                ")" | "]" | "}" if brackets == 0 => return Err("Délimiteur inattendu".into()),
                ")" | "]" | "}" => brackets -= 1,
                _ if brackets != 0 => {}
                "if" | "while" | "for" | "switch" => {
                    self.next();
                    self.at = self.bounds()?.1 + 1;
                    continue;
                }
                "case" | "otherwise" | "end" => {
                    if !matches!(self.t[self.at - 1].s, "\n" | ";" | ",") {
                        return Err("Séparateur attendu avant la fin de la branche".into());
                    }
                    return Ok(self.at);
                }
                "else" | "elseif" => return Err("else hors condition".into()),
                _ => {}
            }
            self.next();
        }
        Err("end manquant pour switch".into())
    }

    pub(super) fn switch_block(&mut self, depth: usize, stop: usize) -> Result<()> {
        let selector = self.expr(0, false)?;
        let target = key(&selector)?;
        if !matches!(self.peek(), "\n" | ";" | ",") {
            return Err("Séparateur attendu après switch".into());
        }
        self.separators();
        let mut taken = false;
        let mut fallback = false;
        while self.at < stop {
            if self.take("end") {
                return Ok(());
            }
            if fallback {
                return Err("Branche après otherwise".into());
            }
            fallback = self.take("otherwise");
            let selected = if fallback {
                !taken
            } else {
                self.expect("case")?;
                if matches!(
                    self.peek(),
                    "" | "\n" | ";" | "," | "case" | "otherwise" | "end"
                ) {
                    return Err("Expression attendue après case".into());
                }
                if taken {
                    self.next_clause(stop)?;
                    continue;
                }
                self.steps += 1;
                if self.steps > 100_000 {
                    return Err("Budget de calcul dépassé dans switch".into());
                }
                let label = self.expr(0, false)?;
                self.case_matches(&selector, &target, &label)?
            };
            if !matches!(self.peek(), "\n" | ";" | ",") {
                return Err("Séparateur attendu après case ou otherwise".into());
            }
            let start = self.at;
            let boundary = self.next_clause(stop)?;
            if selected {
                self.at = start;
                self.block(depth + 1, boundary)?;
                taken = true;
                self.at = boundary;
            }
        }
        Err("end manquant pour switch".into())
    }
}
