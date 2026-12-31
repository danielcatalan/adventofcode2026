#[derive(Clone, Debug)]
pub enum Button {
    Nothing,
    Number(usize),
    Mult(usize),
    Divide(usize),
    Replace { a: usize, b: usize },
    Oct,
    Backspace,
}

impl Button {
    pub fn apply(&self, display_val: usize) -> usize {
        match self {
            Self::Nothing => display_val,
            Self::Number(val) => apply_number(display_val, *val),
            Self::Mult(val) => apply_multiply(display_val, *val),
            Self::Divide(val) => apply_divide(display_val, *val),
            Self::Replace { a, b } => apply_replace(display_val, *a, *b),
            Self::Oct => apply_oct(display_val),
            Self::Backspace => apply_backspace(display_val),
        }
    }
}

fn apply_number(display_val: usize, num2apply: usize) -> usize {
    let mut display_val = display_val.to_string();
    display_val.push_str(&num2apply.to_string());

    display_val.parse().expect("Could not parse back to usize")
}

fn apply_multiply(display_val: usize, num2apply: usize) -> usize {
    display_val * num2apply
}

fn apply_divide(display_val: usize, num2apply: usize) -> usize {
    display_val / num2apply
}

fn apply_replace(display_val: usize, val_a: usize, val_b: usize) -> usize {
    let display_val = display_val.to_string();
    let val_a = val_a.to_string();
    let val_b = val_b.to_string();
    let display_val = display_val.replace(&val_a, &val_b);

    display_val.parse().expect("Could not parse back to usize")
}

fn apply_oct(display_val: usize) -> usize {
    let display_val = format!("{display_val:o}");

    display_val.parse().expect("Could not parse back to usize")
}

fn apply_backspace(display_val: usize) -> usize {
    let display_val = display_val.to_string();

    let s = &display_val[..display_val.len() - 1];
    if s.len() == 0 {
        return 0;
    }
    s.parse().expect("Could not parse back to usize")
}
