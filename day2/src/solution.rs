use std::{collections::HashMap, io::BufRead};

pub fn solution1<R: BufRead>(reader: R) -> usize {
    let positions = reader
        .bytes()
        .map(|b| b.expect("Expected a byte value"))
        .map(|b| char::from(b));

    // Run program
    let mut current_pos = 'r';
    let mut total_steps = 0;
    for pos in positions {
        let steps = calc_steps(&current_pos, &pos);
        total_steps = total_steps + steps;
        current_pos = pos;
    }
    total_steps
}

fn calc_steps(current_pos: &char, next_pos: &char) -> usize {
    let current_pos = pos_to_value(*current_pos);
    let next_pos = pos_to_value(*next_pos);

    let diff = next_pos - current_pos;
    if diff < 1 {
        (6 + diff) as usize
    } else {
        diff as usize
    }
}

fn pos_to_value(pos: char) -> isize {
    match pos {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected char {pos}"),
    }
}

pub fn solution2<R: BufRead>(reader: R) -> usize {
    let positions = reader
    .bytes()
    .map(|b|b.expect("Could not get byte value"))
    .map(|b| char::from(b));

    // create counter of positions
    let mut color_counter = HashMap::new();
    for color in positions {
        if color_valid(color){
            let count = color_counter.entry(color).or_insert(0);
            *count = *count + 1;

        }
        else{
            panic!("char \'{color}\' is not a valid color");
        }
    }
    todo!()
}
pub fn color_valid(c: char) -> bool{
    match c {
        'r' | 'o' | 'y' | 'g' | 'b' | 'v' => true,
        _ => false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;
    use test_case::test_case;

    #[test_case("obbvb", 16; "example1")]
    #[test_case("roygbv", 11; "example2")]
    #[test_case("vbgyor", 30; "example3")]
    #[test_case("vvvvvv", 35; "example3")]
    fn test_part1(input: &str, expected: usize) {
        let reader = BufReader::new(input.as_bytes());
        let result = solution1(reader);
        assert_eq!(expected, result)
    }
}
