pub struct TreeMap{
    grid: Vec<Vec<bool>>
}

impl TreeMap {
    pub fn new(grid: Vec<Vec<bool>>) -> Self {
        TreeMap { grid }
    }
}