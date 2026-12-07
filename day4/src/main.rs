use std::collections::HashSet;

#[repr(usize)]
#[derive(Debug, Clone, Copy)]
enum Colour {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl Colour {
    const NUM_COLOURS: usize = 6;
    fn try_from(ch: char) -> Result<Option<Self>, char> {
        Ok(match ch {
            'r' => Some(Colour::Red),
            'o' => Some(Colour::Orange),
            'y' => Some(Colour::Yellow),
            'g' => Some(Colour::Green),
            'b' => Some(Colour::Blue),
            'v' => Some(Colour::Violet),
            '?' => None,
            other => return Err(other),
        })
    }
}

fn find_shortest_instruction_sequence(barcode: Vec<Option<Colour>>) -> i32 {
    let mut colour_positions: [Vec<i32>; Colour::NUM_COLOURS] =
        [vec![], vec![], vec![], vec![], vec![], vec![]];

    for (index, item) in barcode.iter().enumerate() {
        let Some(colour) = item else {
            continue;
        };
        colour_positions[*colour as usize].push(index as i32);
    }

    let mut set_of_distances = HashSet::new();
    for i in 0..Colour::NUM_COLOURS {
        for j in i + 1..Colour::NUM_COLOURS {
            for index_colour_a in colour_positions[i].iter() {
                for index_colour_b in colour_positions[j].iter() {
                    set_of_distances.insert((index_colour_b - index_colour_a).abs());
                }
            }
        }
    }
    let mut k = 1;
    loop {
        if set_of_distances.iter().all(|d| d % k != 0) {
            return k;
        }
        k += 1;
    }
}

fn parse_input(input: &str) -> Vec<Option<Colour>> {
    input
        .chars()
        .map(|c| Colour::try_from(c).expect("Input should be valid"))
        .collect()
}

fn main() {
    for (example, expected) in &[
        ("rgbrgbrgbr", 3),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ] {
        let answer = find_shortest_instruction_sequence(parse_input(*example));
        println!("For example {example}, expected {expected} got {answer}")
    }

    let input = include_str!("input.txt");
    let sum = input
        .lines()
        .into_iter()
        .map(|barcode| find_shortest_instruction_sequence(parse_input(barcode)))
        .sum::<i32>();
    println!("Total required: {sum}");

    let long_barcode = input.replace('\n', "").replace('\r', "");
    let sum_long = find_shortest_instruction_sequence(parse_input(&long_barcode));
    println!("Total required for the long one: {sum_long}");

}
