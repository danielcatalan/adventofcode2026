mod button;
mod parse;

use std::{collections::HashSet, io::BufRead};

use crate::solution::parse::parse_buttons;

pub fn solution1<R: BufRead>(reader: R) -> usize {
    let buttons = parse_buttons(reader);

    let mut distinct_numbers = HashSet::new();

    for but1 in buttons.iter() {
        for but2 in buttons.iter() {
            for but3 in buttons.iter() {
                let val = 0;
                let val = but1.apply(val);
                let val = but2.apply(val);
                let val = but3.apply(val);
                distinct_numbers.insert(val);
            }
        }
    }

    distinct_numbers.iter().sum()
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
