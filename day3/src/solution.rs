use std::io::BufRead;

use crate::{parser::parser, treemap::TreeMap};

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

pub fn solution2<R: BufRead>(reader: R) -> usize {
    let treemap = parser(reader);
    let mut square_counter = 0;

    let trees = treemap.tree_vec();
    let tree_len = trees.len();
    for index1 in 0..tree_len {
        let tree1 = trees[index1];
        for index2 in (index1 + 1)..tree_len {
            let tree2 = trees[index2];
            if is_tree(&treemap, &tree1, &tree2) {
                square_counter += 1;
            }
        }
    }

    square_counter
}

fn is_tree(treemap: &TreeMap, tree1: &(usize, usize), tree2: &(usize, usize)) -> bool {
    // verify  tree2 is bottom right of tree1
    if tree2.0 < tree1.0 {
        return false;
    }
    if tree2.1 <= tree1.1 {
        return false;
    }

    // get vector between the two trees
    let vrow = (tree2.0 - tree1.0) as isize;
    let vcol = (tree2.1 - tree1.1) as isize;
    let v1 = (vrow, vcol);

    // get tree3
    let v2 = rotate(&v1);
    let row3 = v2.0 + tree2.0 as isize;
    let col3 = v2.1 + tree2.1 as isize;
    if !treemap.is_tree_isize(row3, col3) {
        return false;
    }
    let tree3 = (row3, col3);

    // get tree4
    let v3 = rotate(&v2);
    let row4 = v3.0 + tree3.0 as isize;
    let col4 = v3.1 + tree3.1 as isize;
    if !treemap.is_tree_isize(row4, col4) {
        return false;
    }

    return true;
}

fn rotate(v: &(isize, isize)) -> (isize, isize) {
    let vrow1 = v.0;
    let vcol1 = v.1;

    let vrow = vcol1;
    let vcol = -vrow1;
    (vrow, vcol)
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
    fn test_solution(case: (&str, usize)) {
        let input = case.0;
        let expected = case.1;
        let reader = BufReader::new(input.as_bytes());
        let result = solution1(reader);
        assert_eq!(expected, result);
    }
}

#[cfg(test)]
mod tests_part2 {
    use std::io::BufReader;

    use super::*;
    use test_case::test_case;

    static EXAMPLE1: (&str, usize) = (
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        6,
    );
    static EXAMPLE2: (&str, usize) = (
        ".#...
....#
.....
#....
...#.",
        1,
    );
    static EXAMPLE3: (&str, usize) = (
        "#.###
.##.#
##.##
.#.#.
.##.#",
        5,
    );
    static EXAMPLE4: (&str, usize) = (
        "#######
#######
#######
#######
#######
#######
#######",
        196,
    );
    #[test_case(EXAMPLE1; "example1")]
    #[test_case(EXAMPLE2; "example2")]
    #[test_case(EXAMPLE3; "example3")]
    #[test_case(EXAMPLE4; "example4")]
    fn test_solution(case: (&str, usize)) {
        let input = case.0;
        let expected = case.1;
        let reader = BufReader::new(input.as_bytes());
        let result = solution2(reader);
        assert_eq!(expected, result);
    }
}
