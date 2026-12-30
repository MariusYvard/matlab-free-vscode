//! Structural editor feedback only. Never invoke user code while typing.
use super::*;
use std::collections::BTreeSet;

pub fn analyze(source: &str) -> Value {
    let mut errors = vec![];
    let mut symbols = BTreeSet::new();
    let mut blocks = vec![];
    let mut delimiters = vec![];
    let tokens = match lex(source.trim_start_matches('\u{feff}')) {
        Ok(t) => t,
        Err(e) => {
            let line = e
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1);
            return json!({"symbols":[],"errors":[{"line":line,"message":e}]});
        }
    };
    for (i, pair) in tokens.windows(2).enumerate() {
        let t = &pair[0];
        let next = pair[1].s;
        if errors.len() >= 32 {
            break;
        }
        if valid_name(t.s) && (next == "=" || i > 0 && tokens[i - 1].s == "function") {
            symbols.insert(t.s);
        }
        match t.s {
            "(" => delimiters.push((")", t.line)),
            "[" => delimiters.push(("]", t.line)),
            "{" => delimiters.push(("}", t.line)),
            ")" | "]" | "}" => {
                if delimiters.pop().map(|d| d.0) != Some(t.s) {
                    errors.push(
                        json!({"line":t.line,"message":format!("Délimiteur inattendu « {} »",t.s)}),
                    )
                }
            }
            "=" if matches!(next, ";" | "," | "\n" | "") => {
                errors.push(json!({"line":t.line,"message":"Expression attendue après ="}))
            }
            _ if !delimiters.is_empty() => continue,
            "function" => {
                blocks.push((t.s, t.line));
                for w in tokens[i + 1..]
                    .windows(2)
                    .take_while(|w| !matches!(w[0].s, "\n" | "," | ";"))
                {
                    if w[1].s == "(" && valid_name(w[0].s) {
                        symbols.insert(w[0].s);
                        break;
                    }
                }
            }
            "properties" | "methods"
                if next == "(" && !blocks.iter().any(|(s, _)| *s == "classdef") => {}
            "arguments"
                if matches!(next, "(" | "\n" | ";" | ",")
                    && matches!(blocks.last(), Some(("function", _))) =>
            {
                blocks.push((t.s, t.line))
            }
            "for" | "while" | "if" | "switch" | "try" | "parfor" | "classdef" | "methods"
            | "properties" => blocks.push((t.s, t.line)),
            "end" if blocks.pop().is_none() => {
                errors.push(json!({"line":t.line,"message":"end sans bloc ouvert"}))
            }
            "else" | "elseif" if !matches!(blocks.last(), Some(("if", _))) => {
                errors.push(json!({"line":t.line,"message":"Branche sans if"}))
            }
            _ => {}
        }
    }
    for (d, line) in delimiters.into_iter().rev().take(8) {
        errors.push(json!({"line":line,"message":format!("« {d} » manquant")}))
    }
    for (b, line) in blocks.into_iter().rev().take(8) {
        if b != "function" {
            errors.push(json!({"line":line,"message":format!("Bloc {b} sans end")}))
        }
    }
    json!({"symbols":symbols,"errors":errors})
}

#[cfg(test)]
mod tests {
    #[test]
    fn editor() {
        let r = super::analyze("x=unknown(2); % end\nif x>0\ns='['; y=x(end);\nend");
        assert_eq!(r["errors"].as_array().unwrap().len(), 0);
        assert_eq!(r["symbols"][0], "s");
        assert_eq!(
            super::analyze("if true\nx=(1;")["errors"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
    }
}
