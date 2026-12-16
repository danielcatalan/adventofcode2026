use std::{io::BufRead, net::ToSocketAddrs};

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
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Unexpected char {pos}"),
    }
}

pub fn solution2<R: BufRead>(reader: R) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use std::io::BufReader;

    use super::*;

    #[test]
    fn test_example_part1() {
        let input = "obbvb";
        let reader = BufReader::new(input.as_bytes());
        let result = solution1(reader);
        assert_eq!(16, result)
    }
}
