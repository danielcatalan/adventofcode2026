use crate::solution::button::Button;
use regex::Regex;
use std::io::BufRead;

pub fn parse_buttons<R: BufRead>(reader: R) -> Vec<Button> {
    // static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9]{1,}").unwrap())

    let re_number = Regex::new(r"\[(?P<Val>[0-9])\]").unwrap();
    let re_multiply = Regex::new(r"\[\*(?P<Val>[0-9])\]").unwrap();
    let re_divide = Regex::new(r"\[\/(?P<Val>[0-9])\]").unwrap();
    let re_replace = Regex::new(r"\[(?P<ValA>[0-9])->(?P<ValB>[0-9])\]").unwrap();
    let re_octal = Regex::new(r"\[oct\]").unwrap();
    let re_backspace = Regex::new(r"\[bksp\]").unwrap();

    todo!()
}
