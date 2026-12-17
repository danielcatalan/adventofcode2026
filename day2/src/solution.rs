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
    let current_pos = color_to_value(*current_pos);
    let next_pos = color_to_value(*next_pos);

    let diff = next_pos - current_pos;
    if diff < 1 {
        (6 + diff) as usize
    } else {
        diff as usize
    }
}

fn color_to_value(pos: char) -> isize {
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

fn value_to_color(val: isize) -> char{
    match val{
        0 => 'r',
        1 => 'o',
        2 => 'y',
        3 => 'g',
        4 => 'b',
        5 => 'v',
        _ => panic!("unexpected value {val}")
    }
}

pub fn solution2<R: BufRead>(reader: R) -> usize {
    let positions = reader
    .bytes()
    .map(|b|b.expect("Could not get byte value"))
    .map(|b| char::from(b));

    // create counter of colors from program
    let mut color_limit = 0;
    let mut color_counter = HashMap::new();
    for color in positions {
        if color_valid(color){
            let count = color_counter.entry(color).or_insert(0);
            *count = *count + 1;

        }
        else{
            panic!("char \'{color}\' is not a valid color");
        }
        color_limit = color_limit +1;
    }

    // While there are colors in color_counter, find optimal next color
    // starting at 'r'
    let mut current_pos = 'r';
    let mut total_steps = 0;
    for _ in 0..color_limit{
        let optimal_sequence = sequence(current_pos);
        for next_color in optimal_sequence{
            let mut current_count = Option::None;
            if let Some(count) = color_counter.get_mut(&next_color){
                *count = *count - 1;
                current_count = Some(*count);
                 let steps = calc_steps(&current_pos, &next_color);
                total_steps = total_steps + steps;
                current_pos = next_color;
            }
            else {
                continue; // to next optimum color
            }
            // cleanup
            match current_count {
                Some(0) => {
                    color_counter.remove(&next_color);
                }
                _ => {}
            }
            break;

        }
        
    }
    if !color_counter.is_empty(){
        panic!("color_counter should be empty by this point")
    }
    total_steps as usize
}

pub fn color_valid(c: char) -> bool{
    match c {
        'r' | 'o' | 'y' | 'g' | 'b' | 'v' => true,
        _ => false
    }
}

pub fn sequence(color: char) -> Vec<char>{
    let c = color_to_value(color);

    let mut seq = Vec::new();
    for i in (1..=6).rev(){
        let value = (color_to_value(color) + i) % 6;
        seq.push(value_to_color(value));
    }

    seq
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

    #[test_case("rybryb", 32; "example1")]
    #[test_case("vrvbvg", 33; "example2")]
    #[test_case("groovyyoyo", 55; "example3")]
    #[test_case("groovyyoyo", 55; "example4")]
    #[test_case("roygbvroygbvroygbv", 103; "example5")]
    fn test_part2(input: &str, expected: usize) {
        let reader = BufReader::new(input.as_bytes());
        let result = solution2(reader);
        assert_eq!(expected, result)
    }

    #[test]
    fn test_sequence() {
        // test 'r'
        let seq = sequence('r');
        assert_eq!(seq.len(), 6);
        assert_eq!(seq[0], 'r');
        assert_eq!(seq[1], 'v');
        assert_eq!(seq[2], 'b');
        assert_eq!(seq[3], 'g');
        assert_eq!(seq[4], 'y');
        assert_eq!(seq[5], 'o');

        //test 'o'
        let seq = sequence('o');
        assert_eq!(seq.len(), 6);
        assert_eq!(seq[0], 'o');
        assert_eq!(seq[1], 'r');
        assert_eq!(seq[2], 'v');
        assert_eq!(seq[3], 'b');
        assert_eq!(seq[4], 'g');
        assert_eq!(seq[5], 'y');
        
        //test 'b'
        let seq = sequence('b');
        assert_eq!(seq.len(), 6);
        assert_eq!(seq[0], 'b');
        assert_eq!(seq[1], 'g');
        assert_eq!(seq[2], 'y');
        assert_eq!(seq[3], 'o');
        assert_eq!(seq[4], 'r');
        assert_eq!(seq[5], 'v');

    }

}
