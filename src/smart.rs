use chrono::{
    Local,
    format::{Item, StrftimeItems},
};

pub fn valid(index: usize, fmt: &str) -> bool {
    if index == 2 {
        return fmt == "auto" || matches!(fmt.parse::<usize>(), Ok(0..=12));
    }
    !fmt.is_empty()
        && fmt.len() <= 128
        && !fmt.contains("%#")
        && !fmt.chars().any(char::is_control)
        && !StrftimeItems::new(fmt).any(|i| {
            matches!(
                i,
                Item::Error | Item::Literal("\n" | "\t") | Item::Space("\n" | "\t")
            )
        })
}

pub fn expand(rows: &[[String; 2]; 3], token: &str, boundary: bool) -> Option<String> {
    for (i, [trigger, fmt]) in rows[..2].iter().enumerate() {
        if token == trigger && !trigger.is_empty() && valid(i, fmt) {
            return Some(Local::now().format(fmt).to_string());
        }
    }
    let [prefix, fmt] = &rows[2];
    if !boundary || prefix.is_empty() || !valid(2, fmt) {
        return None;
    }
    let mut expr = token.strip_prefix(prefix)?;
    if expr.len() > 128 || !expr.contains(['+', '-', '*', '/', 'x', 'X', '×']) {
        return None;
    }
    let value = calc(&mut expr, 0)?;
    if !expr.is_empty() {
        return None;
    }
    Some(if let Ok(n) = fmt.parse::<usize>() {
        format!("{value:.n$}")
    } else {
        if value != 0.0 && value.abs() < 1e-12 {
            return Some(value.to_string());
        }
        let s = format!("{value:.12}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    })
}

// Precedence climbing over a bounded numeric token. Never execute user text.
fn calc(s: &mut &str, min: u8) -> Option<f64> {
    let negative = s.starts_with('-');
    if negative {
        *s = &s[1..];
    }
    let mut a = if let Some(rest) = s.strip_prefix('(') {
        *s = rest;
        let v = calc(s, 0)?;
        *s = s.strip_prefix(')')?;
        v
    } else {
        let end = s
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(s.len());
        let v = s[..end].parse::<f64>().ok()?;
        *s = &s[end..];
        v
    };
    if negative {
        a = -a;
    }
    while let Some(op) = s.chars().next() {
        let p = match op {
            '+' | '-' => 1,
            '*' | 'x' | 'X' | '×' | '/' => 2,
            _ => break,
        };
        if p < min {
            break;
        }
        *s = &s[op.len_utf8()..];
        let b = calc(s, p + 1)?;
        a = match op {
            '+' => a + b,
            '-' => a - b,
            '/' => a / b,
            _ => a * b,
        };
        if !a.is_finite() {
            return None;
        }
    }
    a.is_finite().then_some(a)
}
