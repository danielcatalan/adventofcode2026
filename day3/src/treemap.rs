use std::slice::Iter;

pub struct TreeMap {
    grid: Vec<Vec<bool>>,
    trees: Vec<(usize, usize)>,
}

impl TreeMap {
    pub fn new(grid: Vec<Vec<bool>>) -> Self {
        let mut trees = Vec::new();
        for row in 0..grid.len() {
            for col in 0..grid[0].len() {
                if grid[row][col] {
                    trees.push((row, col));
                }
            }
        }
        TreeMap { grid, trees }
    }

    pub fn tree_iter(&self) -> Iter<'_, (usize, usize)> {
        self.trees.iter()
    }

    pub fn tree_vec(&self) -> &Vec<(usize, usize)> {
        &self.trees
    }

    fn col_len(&self) -> usize {
        self.grid[0].len()
    }
    fn row_len(&self) -> usize {
        self.grid.len()
    }

    pub fn is_tree(&self, row: usize, col: usize) -> bool {
        self.grid[row][col]
    }

    pub fn is_tree_isize(&self, row: isize, col: isize) -> bool {
        if row < 0 || row >= self.grid.len() as isize {
            return false;
        }
        let row = row as usize;
        if col < 0 || col >= self.grid[row].len() as isize {
            return false;
        }
        let col = col as usize;
        self.grid[row][col]
    }

    pub fn get_trees_from_col(&self, pos: &(usize, usize)) -> Vec<(usize, usize)> {
        let row_start = pos.0 + 1;
        let col_start = pos.1;
        let mut trees_in_col = Vec::new();

        for row in row_start..self.row_len() {
            if self.grid[row][col_start] {
                trees_in_col.push((row, col_start));
            }
        }
        trees_in_col
    }

    pub fn get_trees_from_row(&self, pos: &(usize, usize)) -> Vec<(usize, usize)> {
        let row_start = pos.0;
        let col_start = pos.1 + 1;
        let mut trees_in_row = Vec::new();

        for col in col_start..self.col_len() {
            if self.grid[row_start][col] {
                trees_in_row.push((row_start, col));
            }
        }
        trees_in_row
    }
}
