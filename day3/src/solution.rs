use std::io::BufRead;

use crate::parser::parser;


pub fn solution1<R:BufRead>(reader: R) -> usize {
    let treemap = parser(reader);
    
    todo!()
}


#[cfg(test)]
mod tests {
    use std::io::BufReader;

use super::*;

    #[test]
    fn test_solution1() {
        let input = "#...#
.....
.....
.....
#...#";
        let reader = BufReader::new(input.as_bytes());
        let result = solution1(reader);
        assert_eq!(1,result);
    }
}