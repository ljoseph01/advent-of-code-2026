use std::ops::{Index, IndexMut};

type Coord = (i32, i32);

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

    pub fn pos_in_grid(&self, pos: Coord) -> bool {
        pos.0 >= 0 &&
            pos.0 < self.rows() as i32 &&
            pos.1 >= 0 &&
            pos.1 < self.cols() as i32
    }
}

impl<T> Index<Coord> for Grid<T> {
    type Output = T;
    fn index(&self, (r, c): Coord) -> &T {
        assert!(r < (self.rows as i32) && c < (self.cols as i32), "index out of bounds");
        &self.data[(r as usize) * self.cols + (c as usize)]
    }
}

impl<T> IndexMut<Coord> for Grid<T> {
    fn index_mut(&mut self, (r, c): Coord) -> &mut T {
        assert!(r < (self.rows as i32) && c < (self.cols as i32), "index out of bounds");
        &mut self.data[(r as usize) * self.cols + (c as usize)]
    }
}

fn get_trees_in_row_gt_column(
    tree_positions: &Vec<Coord>,
    row: i32,
    gt_col: i32,
) -> Vec<Coord> {
    let mut out = vec![];
    for pos in tree_positions {
        if pos.0 == row && pos.1 > gt_col {
            out.push(*pos);
        }
    }
    out
}

fn get_tree_positions(grid: &Grid<bool>) -> Vec<Coord> {
    let mut tree_positions = Vec::with_capacity(grid.rows());
    for i in 0..grid.rows() {
        for j in 0..grid.cols() {
            if grid[(i as i32, j as i32)] {
                tree_positions.push((i as i32, j as i32));
            }
        }
    }
    tree_positions
}

fn find_squares(grid: Grid<bool>) -> usize {
    let mut square_count = 0;

    let mut tree_positions = Vec::with_capacity(grid.rows());
    let mut rows_with_trees = Vec::with_capacity(grid.rows());

    for i in 0..grid.rows() {
        let mut have_found_tree_in_row = false;
        for j in 0..grid.cols() {
            if grid[(i as i32, j as i32)] {
                tree_positions.push((i as i32, j as i32));
                if !have_found_tree_in_row {
                    rows_with_trees.push(i as i32);
                    have_found_tree_in_row = true;
                }
            }
        }
    }

    // For each tree, find the next tree in the same row, then see if the other square corners
    // exist
    for top_left in tree_positions.iter() {
        let rest_of_row = get_trees_in_row_gt_column(&tree_positions, top_left.0, top_left.1);
        for top_right in rest_of_row {
            let side_length = top_right.1 - top_left.1;
            if top_left.0 + side_length >= (grid.rows() as i32) {
                continue;
            }
            let bottom_left_exists = grid[(top_left.0 + side_length, top_left.1)];
            let bottom_right_exists = grid[(top_left.0 + side_length, top_left.1 + side_length)];

            if bottom_left_exists && bottom_right_exists {
                square_count += 1;
            }
        }
    }

    square_count
}

fn parse_map_str(map: &str) -> Grid<bool> {
    let lines: Vec<&str> = map.lines().collect();

    let rows = lines.len();
    let cols = lines[0].len();
    let mut grid = Grid::new(rows, cols, false);

    for (i, row) in lines.iter().enumerate() {
        for (j, col) in row.chars().enumerate() {
            if col == '#' {
                grid[(i as i32, j as i32)] = true;
            }
        }
    }
    grid
}

fn get_trees_up_and_right_of_point(tree_positions: &Vec<Coord>, tree: Coord) -> Vec<Coord> {
    let mut trees = vec![];
    for this_tree in tree_positions {
        if *this_tree == tree {
            continue;
        }
        if this_tree.0 > tree.0 {
            continue;
        }
        if this_tree.1 <= tree.1 {
            continue;
        }
        trees.push(*this_tree);
    }
    trees
}

fn find_squares_with_angles(grid: Grid<bool>) -> usize {
    let mut num_trees = 0;
    let tree_positions = get_tree_positions(&grid);
    for first_corner in tree_positions.iter() {
        let candidate_trees = get_trees_up_and_right_of_point(&tree_positions, *first_corner);
        println!("Tree at {first_corner:?} has candidate_trees {candidate_trees:?}");
        for second_corner in candidate_trees {
            let dy = first_corner.0 - second_corner.0;
            let dx = second_corner.1 - first_corner.1;

            let third_corner_pos = (first_corner.0 + dx, first_corner.1 + dy);
            let fourth_corner_pos = (second_corner.0 + dx, second_corner.1 + dy);
            println!("Searching for tree at coords {first_corner:?},  {second_corner:?},  {third_corner_pos:?},  {fourth_corner_pos:?}, {dy}, {dx}");
            if !grid.pos_in_grid(third_corner_pos) { continue; }
            if !grid.pos_in_grid(fourth_corner_pos){ continue; }
            if grid[third_corner_pos] && grid[fourth_corner_pos] {
                println!("Tree found at {first_corner:?},  {second_corner:?},  {third_corner_pos:?},  {fourth_corner_pos:?}, ");
                num_trees += 1;
            }
        }
    }
    num_trees
}

const EXAMPLES_STRAIGHT: &[&str] = &[
    "\
#...#
.....
.....
.....
#...#
",
    "\
.#..#
.....
.....
.#..#
.....
",
    "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
    "\
#####
#####
#####
#####
#####
",
];
const EXAMPLES_ANGLED: &[&str] = &[
"\
#...#
.....
.....
.....
#...#
",
"\
.#...
....#
.....
#....
...#.
",
"\
..#..
.....
#...#
.....
..#..
",
"\
....#..
.......
#......
.......
......#
.......
..#....
",
"\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
",
"\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
",
"\
#.###
.##.#
##.##
.#.#.
.##.#
",
"\
#######
#######
#######
#######
#######
#######
#######
",
];
fn main() {
    for example in EXAMPLES_STRAIGHT {
        let grid = parse_map_str(example);
        let num_squares = find_squares(grid);
        println!("{num_squares} squares found in this grid:\n{example}");
    }
    let input: &str = include_str!("input.txt");
    let grid = parse_map_str(input);
    let num_squares = find_squares(grid);
    println!("{num_squares} squares found in this grid:\n{input}");


    for example in EXAMPLES_ANGLED {
        let grid = parse_map_str(example);
        println!("Searching grid\n{example}");
        let num_squares = find_squares_with_angles(grid);
        println!("{num_squares} angled squares found in this grid:\n{example}");
    }
    let input: &str = include_str!("input.txt");
    let grid = parse_map_str(input);
    let num_squares = find_squares_with_angles(grid);
    println!("{num_squares} angled squares found in this grid:\n{input}");
}
