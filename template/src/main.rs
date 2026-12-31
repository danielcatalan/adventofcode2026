mod solution;

use adventutils::runner;

fn main() {
    runner({{day}}, 1, solution::solution1);
    runner({{day}}, 2, solution::solution2);
}
