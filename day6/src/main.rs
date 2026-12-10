use std::{
    fmt,
    collections::HashMap,
    ops::{Index, IndexMut},
};

const EXAMPLE: &[&str] = &["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];

type LightId = char;

#[derive(Debug)]
pub struct Grid<T> {
    rows: usize,
    cols: usize,
    data: Vec<T>,
}

impl<T: Clone> Grid<T> {
    pub fn new(rows: usize, cols: usize, fill: T) -> Self {
        Self {
            rows,
            cols,
            data: vec![fill; rows * cols],
        }
    }
}

impl<T> Grid<T> {
    pub fn rows(&self) -> usize {
        self.rows
    }
    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn get(&self, r: usize, c: usize) -> Option<&T> {
        (r < self.rows && c < self.cols).then(|| &self.data[r * self.cols + c])
    }

    pub fn row(&self, r: usize) -> &[T] {
        &self.data[r * self.cols..(r + 1) * self.cols]
    }
}
type Coord = (usize, usize);

impl<T> Index<Coord> for Grid<T> {
    type Output = T;
    fn index(&self, (r, c): Coord) -> &T {
        assert!(r < (self.rows) && c < (self.cols), "index out of bounds");
        &self.data[r * self.cols + c]
    }
}

impl<T> IndexMut<Coord> for Grid<T> {
    fn index_mut(&mut self, (r, c): Coord) -> &mut T {
        assert!(r < (self.rows) && c < (self.cols), "index out of bounds");
        &mut self.data[r * self.cols + c]
    }
}

impl<T: fmt::Display> fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Format every cell first, so we know how wide each column needs to be.
        let cells: Vec<String> = self
            .data
            .iter()
            .map(|x| match f.precision() {
                Some(p) => format!("{x:.p$}"),
                None => x.to_string(),
            })
            .collect();

        let mut widths = vec![0; self.cols];
        for (i, s) in cells.iter().enumerate() {
            let w = &mut widths[i % self.cols];
            *w = (*w).max(s.chars().count());
        }

        // max(1): chunks(0) panics. With cols == 0, cells is empty anyway.
        for (r, row) in cells.chunks(self.cols.max(1)).enumerate() {
            if r > 0 {
                writeln!(f)?;
            }
            for (c, cell) in row.iter().enumerate() {
                if c > 0 {
                    f.write_str(" ")?;
                }
                let w = widths[c];
                write!(f, "{cell:>w$}")?;
            }
        }
        Ok(())
    }
}

fn parse_single_line(x: &str) -> (LightId, impl IntoIterator<Item = LightId>) {
    let (left, right) = x.split_at(x.find('-').expect("Bad input (no -)"));
    let (_, right) = right.split_at(1);
    let (single, multiple) = if left.len() == 1 {
        (left, right)
    } else if right.len() == 1 {
        (right, left)
    } else {
        panic!("We need either left or right to be of length 1");
    };
    (
        single.chars().next().expect("len is 1"),
        multiple
            .split(",")
            .map(|s| s.chars().next().expect("should have a char")),
    )
}

fn parse_connections(input: &[&str]) -> HashMap<LightId, Vec<LightId>> {
    let mut out: HashMap<LightId, Vec<LightId>> = HashMap::new();
    for line in input {
        let (light, its_connections) = parse_single_line(line);
        let its_connections: Vec<_> = its_connections.into_iter().collect();
        out.entry(light)
            .or_default()
            .extend(its_connections.clone());
        for other_light in its_connections {
            out.entry(other_light).or_default().push(light);
        }
    }
    out
}

fn build_grid(connections: HashMap<LightId, Vec<LightId>>) -> Grid<LightId> {
    let side_length = connections.len().isqrt();
    let mut grid = Grid::new(side_length, side_length, '\0');

    let corners: Vec<_> = connections
        .iter()
        .filter(|(_light, its_connections)| its_connections.len() == 2)
        .map(|x| (x.0.clone(), x.1.clone()))
        .collect();
    let edges: Vec<_> = connections
        .iter()
        .filter(|(_light, its_connections)| its_connections.len() == 3)
        .map(|x| (x.0.clone(), x.1.clone()))
        .collect();
    let middles: Vec<_> = connections
        .iter()
        .filter(|(_light, its_connections)| its_connections.len() == 4)
        .map(|x| (x.0.clone(), x.1.clone()))
        .collect();

    println!("corners {corners:?}");
    println!("edges {edges:?}");
    println!("middles {middles:?}");

    assert!(corners.len() == 4, "Didn't get 4 corners");
    assert!(edges.len() == (dbg!(side_length) - 2) * 4, "Wrong number of edges");
    assert!(
        middles.len() == (side_length - 2) * (side_length - 2),
        "Wrong number of middles"
    );

    let mut corners_iter = corners.into_iter();
    let (top_left, top_left_connections) = corners_iter.next().expect("first element with len=2");
    
    let mut top_left_connections_iter = top_left_connections.into_iter();

    grid[(0, 0)] = top_left;
    grid[(0, 1)] = top_left_connections_iter.next().unwrap();
    grid[(1, 0)] = top_left_connections_iter.next().unwrap();

    for diag_idx in 1..side_length {
        let above = grid[(diag_idx - 1, diag_idx)];
        let left = grid[(diag_idx, diag_idx - 1)];


    }
    println!("{grid}");

    grid
}

fn main() {
    let parsed_example = parse_connections(EXAMPLE);
    println!("{parsed_example:?}");
    build_grid(parsed_example);
}
