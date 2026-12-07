use std::collections::{HashMap, HashSet};

#[derive(Debug)]
enum Button {
    Append(i32),
    Multiply(i32),
    Div(i32),
    Replace { from: i32, to: i32 },
    Octal,
    Backspace,
}

impl Button {
    fn apply_and_truncate_to_4(&self, input: i32) -> (i32, bool) {
        let output = self.apply(input);
        if output >= 10000 {
            (input, true)
        } else {
            (output, false)
        }
    }
    fn apply(&self, input: i32) -> i32 {
        match self {
            Self::Append(x) => {
                if input == 0 {
                    *x
                } else {
                    format!("{input}{x}").parse().unwrap()
                }
            }
            Self::Multiply(x) => input * x,
            Self::Div(x) => input / x,
            Self::Replace { from, to } => format!("{input}")
                .replace(from.to_string().as_str(), to.to_string().as_str())
                .parse()
                .unwrap(),
            Self::Octal => format!("{input:o}").parse().unwrap(),
            Self::Backspace => {
                let mut input = input.to_string();
                if input.len() <= 1 {
                    0
                } else {
                    input.pop();
                    input.parse().unwrap()
                }
            }
        }
    }
}

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct CacheKey {
    current: i32,
    presses_left: usize,
}

fn find_all_reachable(
    current: i32,
    presses_left: usize,
    buttons: &[Button],
    already_calculated: &mut HashMap<CacheKey, HashSet<i32>>,
) -> HashSet<i32> {
    if let Some(x) = already_calculated.get(&CacheKey {
        current,
        presses_left,
    }) {
        return x.clone();
    }

    let mut results = HashSet::new();

    if presses_left <= 0 {
        return results;
    }

    for button in buttons {
        let after_button = button.apply(current);
        results.insert(after_button);
        results.extend(find_all_reachable(
            after_button,
            presses_left - 1,
            buttons,
            already_calculated,
        ));
    }
    already_calculated.insert(
        CacheKey {
            current,
            presses_left,
        },
        results.clone(),
    );
    results
}

fn find_all_reachable_no_depth_limit(
    current: i32,
    buttons: &[Button],
    already_calculated: &mut HashSet<i32>,
    reachable_states: &mut HashSet<i32>,
) {
    // println!("calculating for current state {current}");
    if !already_calculated.insert(current) {
        // println!("Already calculated this state");
        return;
    }

    for button in buttons {
        let (after_button, did_truncate) = button.apply_and_truncate_to_4(current);
        // println!(
        //     "{button:?} [{current}] --> {after_button} {}",
        //     if did_truncate {
        //         "truncated"
        //     } else {
        //         "not truncated"
        //     }
        // );
        reachable_states.insert(after_button);
        if !did_truncate {
            find_all_reachable_no_depth_limit(
                after_button,
                buttons,
                already_calculated,
                reachable_states,
            );
        }
    }
}

fn part_one(buttons: &[Button]) -> HashSet<i32> {
    find_all_reachable(0, 3, buttons, &mut HashMap::new())
}

fn part_two(buttons: &[Button]) -> HashSet<i32> {
    let mut reachable_states = HashSet::new();
    find_all_reachable_no_depth_limit(0, buttons, &mut HashSet::new(), &mut reachable_states);
    reachable_states
}

fn main() {
    let example_buttons = &[
        Button::Append(9),
        Button::Multiply(9),
        Button::Div(2),
        Button::Replace { from: 1, to: 9 },
        Button::Octal,
        Button::Backspace,
    ];

    println!("Example part one: {:?}", part_one(example_buttons));
    let part2 = part_two(example_buttons);
    println!("Example part two: {} {:?}", part2.iter().sum::<i32>(), part2);

    // [1->9] [oct] [*9] [3] [0->9] [bksp] [/2] [*8] [7]
    let input_buttons = &[
        Button::Replace { from: 1, to: 9 },
        Button::Octal,
        Button::Multiply(9),
        Button::Append(3),
        Button::Replace { from: 0, to: 9 },
        Button::Backspace,
        Button::Div(2),
        Button::Multiply(8),
        Button::Append(7),
    ];

    println!(
        "Real part one: {}",
        part_one(input_buttons).iter().sum::<i32>()
    );
    println!(
        "Real part two: {}",
        part_two(input_buttons).iter().sum::<i32>()
    );
}
