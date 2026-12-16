// use regex::Regex;
use std::io::BufRead;
// use std::sync::LazyLock;

pub fn parse_to_iter<R: BufRead>(reader: R) -> impl Iterator<Item = usize> {
    let x = reader
        .lines()
        .map(|line| parse_line(line.expect("line should be a string")));
    return x;
}

fn parse_line(line: String) -> usize {
    // static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9]{1,}").unwrap());
    let num: usize = line.parse().expect("could not convert");
    return num;
}
