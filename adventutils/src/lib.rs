use colored::Colorize;
use std::{fs::File, io::BufReader};

pub fn runner<F>(day: usize, solutionnum: usize, solutionfn: F)
where
    F: Fn(BufReader<File>) -> usize,
{
    println!("Calculating solution{solutionnum}...");
    let filename = format!("day{day}/input/input.txt");
    let reader = reader(&filename);
    let solution = solutionfn(reader);
    let solution = solution.to_string().green();
    println!("Solution{solutionnum}: {solution}");

    println!("...Done.\n")
}

pub fn reader(path: &str) -> BufReader<File> {
    let f = File::open(path).unwrap();
    BufReader::new(f)
}
