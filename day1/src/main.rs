mod parser;
mod solution;

use adventutils::runner;

fn main() {
    runner(1, 1, solution::solution1);
    runner(1, 2, solution::solution2);
}
// fn part1() {
//     println!("Calculating solution1...\n");
//     let reader = adventutils::reader("day1/input.txt");
//     let solution = solution::solution1(reader);
//     println!("Solution1: {solution}");

//     println!("\n...Done.")
// }

// fn part2() {
//     println!("Calculating solution2...\n");
//     let reader = adventutils::reader("day1/input.txt");
//     let solution = solution::solution2(reader);
//     println!("Solution2: {solution}");

//     println!("\n...Done.")
// }
