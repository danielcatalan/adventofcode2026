use std::io::BufRead;

pub fn solution1<R: BufRead>(reader: R) -> usize {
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
        let input = "Example input here";
        let expected = 0;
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
