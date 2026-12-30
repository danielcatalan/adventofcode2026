use crate::solution::button::Button;
use regex::Regex;
use std::io::BufRead;

pub fn parse_buttons<R: BufRead>(reader: R) -> Vec<Button> {
    let input = String::from_iter(
        reader
            .bytes()
            .map(|b| char::from(b.expect("Could not convert to u8"))),
    );

    parse_all(&input)
}
fn parse_all(input: &str) -> Vec<Button> {
    let mut buttons = Vec::new();
    buttons.push(Button::Nothing);

    // parse numbers
    let mut numbers = parse_number(&input);
    buttons.append(&mut numbers);

    // parse mults
    let mut mults = parse_multiply(&input);
    buttons.append(&mut mults);

    // parse divides
    let mut divides = parse_divide(&input);
    buttons.append(&mut divides);

    // parse replace
    let mut repls = parse_replace(&input);
    buttons.append(&mut repls);

    let mut octs = parse_oct(&input);
    buttons.append(&mut octs);

    let mut backspaces = parse_back(&input);
    buttons.append(&mut backspaces);

    buttons
}

fn parse_number(input: &str) -> Vec<Button> {
    let re_number = Regex::new(r"\[(?P<Val>[0-9])\]").unwrap();

    let caps = re_number.captures_iter(input);
    caps.map(|g| g["Val"].parse::<usize>().expect("could not parse to int"))
        .map(|n| Button::Number(n))
        .collect()
}

fn parse_multiply(input: &str) -> Vec<Button> {
    let re_multiply = Regex::new(r"\[\*(?P<Val>[0-9])\]").unwrap();

    let caps = re_multiply.captures_iter(input);
    caps.map(|g| g["Val"].parse::<usize>().expect("could not parse to int"))
        .map(|n| Button::Mult(n))
        .collect()
}

fn parse_divide(input: &str) -> Vec<Button> {
    let re_divide = Regex::new(r"\[\/(?P<Val>[0-9])\]").unwrap();
    let caps = re_divide.captures_iter(input);
    caps.map(|g| g["Val"].parse::<usize>().expect("could not parse to int"))
        .map(|n| Button::Divide(n))
        .collect()
}

fn parse_replace(input: &str) -> Vec<Button> {
    let re_replace = Regex::new(r"\[(?P<ValA>[0-9])->(?P<ValB>[0-9])\]").unwrap();
    let caps = re_replace.captures_iter(input);
    caps.map(|g| {
        (
            g["ValA"].parse::<usize>().expect("could not parse to int"),
            g["ValB"].parse::<usize>().expect("could not parse to int"),
        )
    })
    .map(|tup| Button::Replace { a: tup.0, b: tup.1 })
    .collect()
}

fn parse_oct(input: &str) -> Vec<Button> {
    let re_octal = Regex::new(r"\[oct\]").unwrap();
    let find = re_octal.find_iter(input);
    find.map(|_m| Button::Oct).collect()
}

fn parse_back(input: &str) -> Vec<Button> {
    let re_backspace = Regex::new(r"\[bksp\]").unwrap();
    let find = re_backspace.find_iter(input);
    find.map(|_m| Button::Backspace).collect()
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

    #[test]
    fn test_parser() {
        let input = "[*5] [*6] [1] [oct] [0->8] [bksp] [7] [/3] [1->9]";
        let result = parse_all(input);
        assert_eq!(result.len(), 10);

        assert_matches!(result[0], Button::Nothing);
        assert_matches!(result[1], Button::Number(1));
        assert_matches!(result[2], Button::Number(7));
        assert_matches!(result[3], Button::Mult(5));
        assert_matches!(result[4], Button::Mult(6));
        assert_matches!(result[5], Button::Divide(3));
        assert_matches!(result[6], Button::Replace { a: 0, b: 8 });
        assert_matches!(result[7], Button::Replace { a: 1, b: 9 });
        assert_matches!(result[8], Button::Oct);
        assert_matches!(result[9], Button::Backspace);
    }
}
