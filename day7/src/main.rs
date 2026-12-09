use std::{
    collections::HashMap,
    ops::{Add, Sub},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Position(i32, i32);

#[derive(Debug, Clone, PartialEq, Eq)]
struct RelativePosition {
    from: String,
    to: String,
    offset: Position,
}

impl Add<Position> for Position {
    type Output = Position;
    fn add(self, rhs: Position) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl Sub<Position> for Position {
    type Output = Position;
    fn sub(self, rhs: Position) -> Self::Output {
        Self(self.0 - rhs.0, self.1 - rhs.1)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Between {
    nodes_in_order: [String; 3],
}

impl Between {
    fn resolve_first(middle: Position, last: Position) -> Position {
        Position(
            middle.0 - (last.0 - middle.0),
            middle.1 - (last.1 - middle.1),
        )
    }
    fn resolve_middle(first: Position, last: Position) -> Position {
        Position((first.0 + last.0) / 2, (first.1 + last.1) / 2)
    }
    fn resolve_last(first: Position, middle: Position) -> Position {
        Position(
            middle.0 + (middle.0 - first.0),
            middle.1 + (middle.1 - first.1),
        )
    }
}

#[derive(Debug)]
enum PartialInformation {
    Relative(RelativePosition),
    Between(Between),
}

#[derive(Debug)]
struct Waypoints {
    waypoints: HashMap<String, Position>,
    partials: Vec<PartialInformation>,
}

impl Waypoints {
    fn get(&self, waypoint: &str) -> Option<&Position> {
        self.waypoints.get(waypoint)
    }
}

fn find_waypoint(waypoints: &mut Waypoints, waypoint: &str) -> Position {
    let mut something_done = true;
    loop {
        if !something_done {
            panic!("no progress made");
        }
        if let Some(pos) = waypoints.get(waypoint) {
            return *pos;
        };
        something_done = false;
        waypoints.partials.retain(|partial| match partial {
            PartialInformation::Relative(rel) => {
                match (
                    waypoints.waypoints.get(&rel.from).copied(),
                    waypoints.waypoints.get(&rel.to).copied(),
                ) {
                    // We know everything this rule can give us, don't keep it
                    (Some(_), Some(_)) => false,
                    (Some(from), None) => {
                        waypoints
                            .waypoints
                            .insert(rel.to.clone(), from - rel.offset);
                        something_done = true;
                        false
                    }
                    (None, Some(to)) => {
                        waypoints
                            .waypoints
                            .insert(rel.from.clone(), to + rel.offset);
                        something_done = true;
                        false
                    }
                    (None, None) => true,
                }
            }
            PartialInformation::Between(bet) => {
                let get = |x| waypoints.waypoints.get(x);
                match (
                    get(&bet.nodes_in_order[0]),
                    get(&bet.nodes_in_order[1]),
                    get(&bet.nodes_in_order[2]),
                ) {
                    (Some(first), Some(middle), None) => {
                        waypoints.waypoints.insert(
                            bet.nodes_in_order[2].clone(),
                            Between::resolve_last(*first, *middle),
                        );
                        something_done = true;
                        false
                    }
                    (Some(first), None, Some(last)) => {
                        waypoints.waypoints.insert(
                            bet.nodes_in_order[1].clone(),
                            Between::resolve_middle(*first, *last),
                        );
                        something_done = true;
                        false
                    }
                    (None, Some(middle), Some(last)) => {
                        waypoints.waypoints.insert(
                            bet.nodes_in_order[0].clone(),
                            Between::resolve_first(*middle, *last),
                        );
                        something_done = true;
                        false
                    }
                    _ => true,
                }
            }
        });
    }
}

fn parse_pos(pos_str: &str) -> Position {
    let pos = pos_str.split_once(",").unwrap();
    Position(pos.0.parse().unwrap(), pos.1.parse().unwrap())
}

enum LineInfo {
    Pos((String, Position)),
    Partial(PartialInformation),
}

fn parse_line(line: &str) -> LineInfo {
    let (waypoint, pos_str) = line.split_once(" is ").unwrap();
    if let Some((_, abs_str)) = pos_str.split_once("at ") {
        LineInfo::Pos((waypoint.into(), parse_pos(abs_str)))
    } else if let Some((rel_str, anchor)) = pos_str.split_once(" from ") {
        LineInfo::Partial(PartialInformation::Relative(RelativePosition {
            from: waypoint.into(),
            to: anchor.into(),
            offset: parse_pos(rel_str),
        }))
    } else if let Some((_, after_between)) = pos_str.split_once("between ")
        && let Some((first, second)) = after_between.split_once(" and ")
    {
        LineInfo::Partial(PartialInformation::Between(Between {
            nodes_in_order: [first.into(), waypoint.into(), second.into()],
        }))
    } else {
        panic!("Bad input {line}")
    }
}

fn parse_input(input: &str) -> Waypoints {
    let mut waypoints = HashMap::new();
    let mut partials = Vec::new();

    for line in input.lines() {
        match parse_line(line) {
            LineInfo::Pos((w, p)) => {
                waypoints.insert(w, p);
            }
            LineInfo::Partial(p) => {
                partials.push(p);
            }
        };
    }
    Waypoints {
        waypoints,
        partials,
    }
}

const EXAMPLE_TEXT: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

const INPUT: &str = include_str!("input.txt");

fn main() {
    let mut waypoints = parse_input(EXAMPLE_TEXT);
    let shovel = find_waypoint(&mut waypoints, "SHOVEL");
    println!("The example shovel is at position {shovel:?}");

    let mut waypoints = parse_input(INPUT);
    let shovel = find_waypoint(&mut waypoints, "SHOVEL");
    println!("The shovel is at position {shovel:?}");
    let x = find_waypoint(&mut waypoints, "X");
    println!("The X is at position {x:?}");
}
