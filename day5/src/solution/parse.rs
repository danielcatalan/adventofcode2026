use crate::solution::button::Button;
use regex::Regex;
use std::io::BufRead;

pub fn parse_buttons<R: BufRead>(reader: R) -> Vec<Button> {
    let input = String::from_iter(
        reader
            .bytes()
            .map(|b| char::from(b.expect("Could not convert to u8"))),
    );

    // static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9]{1,}").unwrap())

    // let re_number = Regex::new(r"\[(?P<Val>[0-9])\]").unwrap();
    let re_multiply = Regex::new(r"\[\*(?P<Val>[0-9])\]").unwrap();
    let re_divide = Regex::new(r"\[\/(?P<Val>[0-9])\]").unwrap();
    let re_replace = Regex::new(r"\[(?P<ValA>[0-9])->(?P<ValB>[0-9])\]").unwrap();
    let re_octal = Regex::new(r"\[oct\]").unwrap();
    let re_backspace = Regex::new(r"\[bksp\]").unwrap();

    let mut buttons = Vec::new();
    let mut numbers = parse_number(&input);
    buttons.append(&mut numbers);

    todo!()
}

fn parse_number(input: &str) -> Vec<Button> {
    let re_number = Regex::new(r"\[(?P<Val>[0-9])\]").unwrap();

    let caps = re_number.captures_iter(input);
    let nums = caps
        .map(|g| g["Val"].parse::<usize>().expect("could not parse to int"))
        .map(|n| Button::Number(n))
        .collect();

    nums
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;

    #[test]
    fn test_parse_number() {
        let input = "[*5] [*6] [1] [oct] [0->8] [bksp] [7] [/3] [1->9]";
        let result = parse_number(input);
        assert_eq!(result.len(), 2);

        assert_matches!(result[0], Button::Number(1));
        assert_matches!(result[1], Button::Number(7));
    }
}
