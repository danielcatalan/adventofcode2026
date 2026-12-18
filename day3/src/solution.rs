use std::io::BufRead;

use crate::parser::parser;


pub fn solution1<R:BufRead>(reader: R) -> usize {
    let treemap = parser(reader);

    todo!("Solution not implemented")
}


#[cfg(test)]
mod tests {
    use std::io::BufReader;
    use test_case::test_case;
    use super::*;

    static EXAMPLE1: (&str,usize) = ("#...#
.....
.....
.....
#...#", 1);

    #[test_case(EXAMPLE1; "example1")]
    fn test_solution1(case: (&str,usize)) {
        let input = case.0;
        let expected = case.1;
        let reader = BufReader::new(input.as_bytes());
        let result = solution1(reader);
        assert_eq!(expected,result);
    }
}