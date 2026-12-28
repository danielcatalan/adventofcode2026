#[derive(Debug)]
pub enum Button {
    Number(usize),
    Mult(usize),
    Divide(usize),
    Replace { a: usize, b: usize },
    Oct,
    Backspace,
}
