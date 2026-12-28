mod button;
mod parse;

use std::io::BufRead;

use crate::solution::parse::parse_buttons;

pub fn solution1<R: BufRead>(reader: R) -> usize {
    let buttons = parse_buttons(reader);

    todo!()
}

#[cfg(test)]
mod tests {
    use std::io::BufReader;

    use super::*;

    #[test]
    fn test_solution1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let expected = 4268;
        let reader = BufReader::new(input.as_bytes());
        let result = solution1(reader);
        assert_eq!(expected, result);
    }
}
