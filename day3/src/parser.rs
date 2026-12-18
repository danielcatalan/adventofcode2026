use std::io::BufRead;

use crate::treemap::TreeMap;

pub fn parser<R: BufRead>(reader: R) -> TreeMap {
    let lines = reader.lines()
        .map(|s| s.expect("Could not get line"));
    let mut treemap: Vec<_> = Vec::new();
    for line in lines {
        let it = line.as_bytes().iter()
        .map(|b| is_tree(*b));
        treemap.push(it.collect());
    }
    TreeMap::new(treemap)
}

fn is_tree(b: u8) -> bool{
    match b {
        b'#' => true,
        b'.' => false,
        _ => panic!("unexpected char value {b}")
    }
}