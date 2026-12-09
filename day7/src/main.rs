use std::collections::HashMap;

type Position = (i32, i32);
#[derive(Debug, Clone, PartialEq, Eq)]
struct RelativePosition {
    position: Position,
    relative_to: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
struct AbsolutePosition {
    position: Position,
}

impl RelativePosition {
    fn to_absolute(&self, relatives_position: Position) -> AbsolutePosition {
        AbsolutePosition {
            position: (
                relatives_position.0 + self.position.0,
                relatives_position.1 + self.position.1,
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Between {
    other_nodes: [String; 2],
}

impl Between {
    fn resolve(first: Position, second: Position) -> AbsolutePosition {
        AbsolutePosition {
            position: ((first.0 + second.0) / 2, (first.1 + second.1) / 2),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum WaypointPosition {
    Absolute(AbsolutePosition),
    Relative(RelativePosition),
    Between(Between),
}

#[derive(Debug, PartialEq, Eq)]
struct Waypoints {
    waypoints: HashMap<String, WaypointPosition>,
}

impl Waypoints {
    fn get_all_relatives(&self) -> Vec<(&str, RelativePosition)> {
        self.waypoints
            .iter()
            .filter_map(|(waypoint, location)| match location {
                WaypointPosition::Relative(pos) => Some((waypoint.as_str(), pos.clone())),
                _ => None,
            })
            .collect()
    }

    fn get_all_betweens(&self) -> Vec<(&str, Between)> {
        self.waypoints
            .iter()
            .filter_map(|(waypoint, location)| match location {
                WaypointPosition::Between(pos) => Some((waypoint.as_str(), pos.clone())),
                _ => None,
            })
            .collect()
    }

    fn set_waypoint(&mut self, waypoint: String, position: WaypointPosition) {
        let _ = self.waypoints.insert(waypoint, position);
    }

    fn get(&self, waypoint: &str) -> Option<&WaypointPosition> {
        self.waypoints.get(waypoint)
    }
}

fn find_waypoint(waypoints: &mut Waypoints, waypoint: &str) -> Position {
    loop {
        match waypoints.get(waypoint) {
            Some(WaypointPosition::Absolute(pos)) => return pos.position,
            Some(_) => {}
            None => panic!("Waypoint {waypoint} not found"),
        }
        let mut to_be_updateds = vec![];
        let mut to_be_removed = vec![];
        for (waypoint, position) in waypoints.get_all_relatives() {
            let Some(anchor) = waypoints.get(&position.relative_to) else {
                eprintln!("Couldn't find anchor {}", &position.relative_to);
                to_be_removed.push(String::from(waypoint));
                continue;
            };
            let WaypointPosition::Absolute(anchor_pos) = anchor else {
                continue;
            };
            let new_abs = position.to_absolute(anchor_pos.position);
            println!(
                "Resolved {} from {:?} to {:?}",
                waypoint, &position, &new_abs
            );
            to_be_updateds.push((String::from(waypoint), new_abs));
        }
        for (waypoint, position) in waypoints.get_all_betweens() {
            let Some(first_anchor) = waypoints.get(&position.other_nodes[0]) else {
                to_be_removed.push(waypoint.into());
                continue;
            };
            let Some(second_anchor) = waypoints.get(&position.other_nodes[1]) else {
                to_be_removed.push(waypoint.into());
                continue;
            };
            let (WaypointPosition::Absolute(first_pos), WaypointPosition::Absolute(second_pos)) =
                (first_anchor, second_anchor)
            else {
                continue;
            };
            let new_abs = Between::resolve(first_pos.position, second_pos.position);
            println!(
                "Resolved {} from {:?} to {:?}",
                waypoint, &position, &new_abs
            );
            to_be_updateds.push((String::from(waypoint), new_abs));
        }
        for w in to_be_removed {
            waypoints.waypoints.remove(&w);
        }
        for (name, abs) in to_be_updateds {
            waypoints.set_waypoint(name, WaypointPosition::Absolute(abs));
        }
    }
}

fn parse_pos(pos_str: &str) -> Position {
    let pos = pos_str.split_once(",").unwrap();
    (pos.0.parse().unwrap(), pos.1.parse().unwrap())
}

fn parse_line(line: &str) -> (String, WaypointPosition) {
    let (waypoint, pos_str) = line.split_once(" is ").unwrap();
    if let Some((_, abs_str)) = pos_str.split_once("at ") {
        (
            waypoint.into(),
            WaypointPosition::Absolute(AbsolutePosition {
                position: parse_pos(abs_str),
            }),
        )
    } else if let Some((rel_str, anchor)) = pos_str.split_once(" from ") {
        (
            waypoint.into(),
            WaypointPosition::Relative(RelativePosition {
                position: parse_pos(rel_str),
                relative_to: anchor.into(),
            }),
        )
    } else if let Some((_, after_between)) = pos_str.split_once("between ")
        && let Some((first, second)) = after_between.split_once(" and ")
    {
        (
            waypoint.into(),
            WaypointPosition::Between(Between {
                other_nodes: [first.into(), second.into()],
            }),
        )
    } else {
        panic!("Bad input {line}")
    }
}

fn parse_input(input: &str) -> impl IntoIterator<Item = (String, WaypointPosition)> {
    input.lines().map(parse_line)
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
    let example_parsed: HashMap<String, WaypointPosition> =
        parse_input(EXAMPLE_TEXT).into_iter().collect();

    let mut waypoints = Waypoints {
        waypoints: example_parsed,
    };
    let shovel = find_waypoint(&mut waypoints, "SHOVEL");
    println!("The example shovel is at position {shovel:?}");


    let input_parsed: HashMap<String, WaypointPosition> =
        parse_input(INPUT).into_iter().collect();

    let mut waypoints = Waypoints {
        waypoints: input_parsed,
    };
    let shovel = find_waypoint(&mut waypoints, "SHOVEL");
    println!("The shovel is at position {shovel:?}");
    let x = find_waypoint(&mut waypoints, "X");
    println!("The X is at position {x:?}");
}
