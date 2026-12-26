mod parser;
mod solution;
mod treemap;

use adventutils::runner;

fn main() {
    runner(3, 1, solution::solution1);
    // runner(3, 2, solution::solution2);
}
