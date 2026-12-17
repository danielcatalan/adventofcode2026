// mod parser;
mod solution;

use adventutils::runner;

fn main() {
    runner(2, 1, solution::solution1);
    runner(2, 2, solution::solution2);
}
