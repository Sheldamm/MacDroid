//! A small calculator for the dashboard: keypad (click/touch) or keyboard.
//! Precedence as usual; "%" divides the number before it by 100.

#[derive(Default)]
pub struct Calc {
    pub expr: String,
    pub history: Vec<(String, String)>, // newest first
    done: bool,                         // "=" was pressed: the next digit starts over
}

const OPS: [char; 4] = ['+', '−', '×', '÷'];

impl Calc {
    pub fn key(&mut self, k: &str) {
        match k {
            "AC" => {
                self.expr.clear();
                self.done = false;
            }
            "bs" => {
                if self.done {
                    self.expr.clear();
                    self.done = false;
                } else {
                    self.expr.pop();
                }
            }
            "=" => {
                if let Some(v) = eval(&self.expr) {
                    let r = fmt(v);
                    if self.expr != r {
                        self.history.insert(0, (self.expr.clone(), r.clone()));
                        self.history.truncate(4);
                    }
                    self.expr = r;
                    self.done = true;
                }
            }
            "+" | "−" | "×" | "÷" | "%" => {
                self.done = false;
                let last = self.expr.chars().last();
                if self.expr.is_empty() && k != "−" {
                    return;
                }
                if k != "%" && last.map_or(false, |c| OPS.contains(&c)) {
                    self.expr.pop(); // replace the operator just typed
                }
                if k == "%" && !last.map_or(false, |c| c.is_ascii_digit() || c == ')' || c == '%') {
                    return;
                }
                self.expr.push_str(k);
            }
            "." => {
                if self.done {
                    self.expr.clear();
                    self.done = false;
                }
                let number: String = self.expr.chars().rev().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
                if !number.contains('.') {
                    if number.is_empty() {
                        self.expr.push('0');
                    }
                    self.expr.push('.');
                }
            }
            _ => {
                if self.done {
                    self.expr.clear();
                    self.done = false;
                }
                if self.expr.chars().count() < 40 {
                    self.expr.push_str(k);
                }
            }
        }
    }

    /// The live result while typing (empty when there is nothing to show).
    pub fn preview(&self) -> String {
        if self.done {
            return String::new();
        }
        let trimmed = self.expr.trim_end_matches(|c| OPS.contains(&c));
        match eval(trimmed) {
            Some(v) if fmt(v) != trimmed => fmt(v),
            _ => String::new(),
        }
    }

    /// What the big display shows, and what "Copy" copies.
    pub fn display(&self) -> String {
        let p = self.preview();
        if !p.is_empty() {
            p
        } else if self.expr.is_empty() {
            "0".into()
        } else {
            self.expr.clone()
        }
    }
}

pub fn fmt(v: f64) -> String {
    if !v.is_finite() {
        return "Error".into();
    }
    if v.fract() == 0.0 && v.abs() < 1e15 {
        return format!("{}", v as i64);
    }
    let s = format!("{v:.10}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s.len() > 16 { format!("{v:.6e}") } else { s }
}

pub fn eval(s: &str) -> Option<f64> {
    let toks: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    if toks.is_empty() {
        return None;
    }
    let mut p = Parser { t: toks, i: 0 };
    let v = p.expr()?;
    if p.i == p.t.len() && v.is_finite() { Some(v) } else { None }
}

struct Parser {
    t: Vec<char>,
    i: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.t.get(self.i).copied()
    }
    fn expr(&mut self) -> Option<f64> {
        let mut v = self.term()?;
        while let Some(c) = self.peek() {
            match c {
                '+' => {
                    self.i += 1;
                    v += self.term()?;
                }
                '−' | '-' => {
                    self.i += 1;
                    v -= self.term()?;
                }
                _ => break,
            }
        }
        Some(v)
    }
    fn term(&mut self) -> Option<f64> {
        let mut v = self.factor()?;
        while let Some(c) = self.peek() {
            match c {
                '×' | '*' | 'x' => {
                    self.i += 1;
                    v *= self.factor()?;
                }
                '÷' | '/' => {
                    self.i += 1;
                    let d = self.factor()?;
                    if d == 0.0 {
                        return None;
                    }
                    v /= d;
                }
                _ => break,
            }
        }
        Some(v)
    }
    fn factor(&mut self) -> Option<f64> {
        match self.peek()? {
            '−' | '-' => {
                self.i += 1;
                Some(-self.factor()?)
            }
            '+' => {
                self.i += 1;
                self.factor()
            }
            _ => {
                let mut v = self.primary()?;
                while self.peek() == Some('%') {
                    self.i += 1;
                    v /= 100.0;
                }
                Some(v)
            }
        }
    }
    fn primary(&mut self) -> Option<f64> {
        if self.peek()? == '(' {
            self.i += 1;
            let v = self.expr()?;
            if self.peek() == Some(')') {
                self.i += 1;
            }
            return Some(v);
        }
        let start = self.i;
        while self.peek().map_or(false, |c| c.is_ascii_digit() || c == '.') {
            self.i += 1;
        }
        self.t[start..self.i].iter().collect::<String>().parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn math() {
        assert_eq!(eval("2+3×4"), Some(14.0));
        assert_eq!(eval("(2+3)×4"), Some(20.0));
        assert_eq!(eval("50%×200"), Some(100.0));
        assert_eq!(eval("−3+5"), Some(2.0));
        assert_eq!(eval("1÷0"), None);
        assert_eq!(fmt(0.1 + 0.2), "0.3");
        assert_eq!(fmt(1.0 / 3.0), "0.3333333333");
    }
}
