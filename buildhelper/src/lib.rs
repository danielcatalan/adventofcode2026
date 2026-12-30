use serde::Deserialize;
use std::io;
use std::path::Path;
use std::{
    fs::{self, File},
    io::Write,
};
use ureq;

#[derive(Deserialize)]
struct CookieSettings {
    content: String,
}

pub fn build(year: isize, day: isize) {
    const INPUT_FILE: &str = "input/input.txt";

    // Check if input already exists
    {
        let f = File::open(INPUT_FILE);
        if let Ok(_file) = f {
            return; // file already exists
        }
    }

    let url_day = format!("https://adventofcode.com/{}/day/{}/input", year, day);

    // Read Cookies
    let s = fs::read_to_string("../cookie.toml").unwrap();
    let cookie: CookieSettings = toml::from_str(&s).unwrap();

    // Get input though URL
    let header_value = format!("session={}; Domain=.adventofcode.com", cookie.content);

    let body = ureq::get(url_day.as_str())
        .header("Cookie", header_value.as_str())
        .call()
        .unwrap()
        .body_mut()
        .read_to_string()
        .unwrap();

    let mut f = create_file_with_dirs(INPUT_FILE).unwrap();

    f.write_all(body.as_bytes()).unwrap();
}

fn create_file_with_dirs<P: AsRef<Path>>(path: P) -> io::Result<File> {
    let path = path.as_ref();

    // Create all missing parent directories
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    // Create (or truncate) the file
    File::create(path)
}
