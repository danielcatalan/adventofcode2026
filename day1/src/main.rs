mod parser;
mod solution;

use file2reader;
use std::{fs::File, io::BufReader};

fn main() {
    part1();
    part2();
}
fn part1() {
    println!("Calculating solution1...\n");
    let reader = file2reader::reader("day1/input.txt");
    let solution = solution::solution1(reader);
    println!("Solution1: {solution}");

    println!("\n...Done.")
}

fn part2() {
    println!("Calculating solution2...\n");
    let reader = file2reader::reader("day1/input.txt");
    let solution = solution::solution2(reader);
    println!("Solution2: {solution}");

    println!("\n...Done.")
}
