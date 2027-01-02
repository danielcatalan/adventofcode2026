mod light;
mod parser;

use light::Light;
use parser::parse_input;
use std::{collections::HashMap, io::BufRead};

pub fn solution1<R: BufRead>(reader: R) -> usize {
    let instuctions = parse_input(reader);

    // Create a pool of lights
    let mut light_pool = HashMap::new();
    for instruction in instuctions {
        // Get or create light from ID
        let light_id = instruction.light_id;
        let light1 = light_pool.entry(light_id).or_insert(Light::new(light_id));

        light1.add_connection(&instruction.other_lights);

        // get or create other light and make connections
        for other_id in instruction.other_lights {
            let light_other = light_pool.entry(other_id).or_insert(Light::new(other_id));
            light_other.make_connection(light_id);
        }
    }

    // Find Corners
    let corners: Vec<usize> = light_pool
        .iter()
        .map(|(_k, v)| v)
        .filter(|light| light.is_corner())
        .map(|light| light.id)
        .collect();

    todo!()
}

pub fn solution2<R: BufRead>(reader: R) -> usize {
    todo!()
}

#[cfg(test)]
mod tests {
    use std::io::BufReader;

    use super::*;

    #[test]
    fn test_solution1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let expected = 6;
        let reader = BufReader::new(input.as_bytes());
        let result = solution1(reader);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_solution2() {
        let input = "Example input here";
        let expected = 0;
        let reader = BufReader::new(input.as_bytes());
        let result = solution2(reader);
        assert_eq!(expected, result);
    }
}
