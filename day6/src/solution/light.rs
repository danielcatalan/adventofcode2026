use std::collections::HashSet;

pub struct Light {
    pub id: usize,
    connections: HashSet<usize>,
}

impl Light {
    pub fn new(id: usize) -> Self {
        Light {
            id: id,
            connections: HashSet::new(),
        }
    }
    pub fn add_connection(&mut self, other: &[usize]) {
        for x in other {
            self.connections.insert(*x);
        }
    }

    pub fn make_connection(&mut self, other: usize) {
        self.connections.insert(other);
    }

    pub fn is_corner(&self) -> bool {
        self.connections.len() == 2
    }
    pub fn is_edge(&self) -> bool {
        self.connections.len() == 3
    }
}
