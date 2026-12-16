use std::{fs::File, io::BufReader};

pub fn reader(path: &str) -> BufReader<File> {
    let f = File::open(path).unwrap();
    BufReader::new(f)
}
