use std::io::BufRead;

use crate::parser::parser;

pub fn solution1<R: BufRead>(reader: R) -> usize {
    let treemap = parser(reader);
    let mut square_counter = 0;

    for tree_pos in treemap.tree_iter() {
        let tree_col = treemap.get_trees_from_col(tree_pos);
        let tree_row = treemap.get_trees_from_row(tree_pos);

        for rtree in tree_row.iter() {
            for ctree in tree_col.iter() {
                let col = rtree.1;
                let row = ctree.0;

                if treemap.is_tree(row, col) && ((col - tree_pos.1) == (row - tree_pos.0)) {
                    square_counter = square_counter + 1;
                }
            }
        }
    }

    square_counter
}

#[cfg(test)]
mod tests_part1 {
    use super::*;
    use std::io::BufReader;
    use test_case::test_case;

    static EXAMPLE1: (&str, usize) = (
        "#...#
.....
.....
.....
#...#",
        1,
    );
    static EXAMPLE2: (&str, usize) = (
        "#.###
.##.#
##.##
.#.#.
.##.#",
        1,
    );
    static EXAMPLE3: (&str, usize) = (
        "#..#
.##.
.##.
#..#",
        2,
    );
    static EXAMPLE4: (&str, usize) = (
        "#####
#####
#####
#####
#####",
        30,
    );

    #[test_case(EXAMPLE1; "example1")]
    #[test_case(EXAMPLE2; "example2")]
    #[test_case(EXAMPLE3; "example3")]
    #[test_case(EXAMPLE4; "example4")]
    fn test_solution1(case: (&str, usize)) {
        let input = case.0;
        let expected = case.1;
        let reader = BufReader::new(input.as_bytes());
        let result = solution1(reader);
        assert_eq!(expected, result);
    }
}
