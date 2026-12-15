use crate::parser;
use std::{collections::HashMap, io::BufRead};

struct Container {
    id: usize,
    count: usize,
}

fn get_sorted_containers<R: BufRead>(reader: R) -> Vec<Container> {
    let container_ids = parser::parse_to_iter(reader);
    let mut container_count: HashMap<usize, usize> = HashMap::new();

    // Count containers of same id
    for container_id in container_ids {
        let count = container_count.entry(container_id).or_insert(0);
        *count = *count + 1;
    }

    // Sort containers by count
    let containers = container_count.iter().map(|entry| Container {
        id: *entry.0,
        count: *entry.1,
    });
    let mut vcontainers = Vec::from_iter(containers);
    vcontainers.sort_by(|a, b| a.count.cmp(&b.count));
    vcontainers
}

pub fn solution1<R: BufRead>(reader: R) -> usize {
    let vcontainers = get_sorted_containers(reader);
    let length = vcontainers.len();
    let a = vcontainers[length - 1].id;
    let b = vcontainers[length - 2].id;
    let c = vcontainers[length - 3].id;
    a * b * c
}

pub fn solution2<R: BufRead>(reader: R) -> usize {
    let vcontainers = get_sorted_containers(reader);
    let length = vcontainers.len();
    let a = vcontainers[0].id;
    let b = vcontainers[1].id;
    let c = vcontainers[2].id;
    a * b * c
}

#[cfg(test)]
mod tests {
    use std::io::BufReader;

    use super::*;

    #[test]
    fn test_example1() {
        let reader = get_input();
        let result = solution1(reader);
        assert_eq!(result, 186276)
    }

    #[test]
    fn test_example2() {
        let reader = get_input();
        let result = solution2(reader);
        assert_eq!(result, 193050)
    }

    fn get_input() -> BufReader<&'static [u8]> {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let reader = BufReader::new(input.as_bytes());
        reader
    }
}
