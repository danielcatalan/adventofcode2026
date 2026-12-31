mod solution;

use adventutils::runner;

fn main() {
    runner(5, 1, solution::solution1);
    runner(5, 2, solution::solution2);
}
