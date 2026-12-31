mod button;
mod parse;

use std::{collections::HashSet, io::BufRead};

use crate::solution::{button::Button, parse::parse_buttons};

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

pub fn solution2<R: BufRead>(reader: R) -> usize {
    let buttons = parse_buttons(reader);

    let mut distinct_numbers = HashSet::new();
    distinct_numbers.insert(0);
    let display_value = 0;

    recursive_button_press(display_value, &mut distinct_numbers, &buttons, 0);

    distinct_numbers.iter().sum()
}

fn recursive_button_press(
    display_value: usize,
    distinct_numbers: &mut HashSet<usize>,
    buttons: &Vec<Button>,
    depth: usize,
) {
    // if depth >= 200 {
    //     panic!("**depth limit reached**")
    // }
    for but in buttons.iter() {
        match but {
            Button::Nothing => {
                continue;
            }
            _ => {}
        }

        let new_value = but.apply(display_value);

        if distinct_numbers.contains(&new_value) {
            continue;
        } else if new_value >= 10000 {
            continue;
        } else {
            distinct_numbers.insert(new_value);
            recursive_button_press(new_value, distinct_numbers, buttons, depth + 1);
        }
    }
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

    #[test]
    fn test_solution2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let expected = 35332647;
        let reader = BufReader::new(input.as_bytes());
        let result = solution2(reader);
        assert_eq!(expected, result);
    }
}
