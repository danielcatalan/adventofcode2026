mod parser;
mod solution;

use adventutils::runner;

fn main() {
    runner(1, 1, solution::solution1);
    runner(1, 2, solution::solution2);
}
