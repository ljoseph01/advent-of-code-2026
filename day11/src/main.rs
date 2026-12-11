#[derive(Debug)]
enum Operation {
    Add(i64),
    ValSubAcc(i64),
}

impl Operation {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Self::Add(x) => acc + x,
            Self::ValSubAcc(x) => x - acc,
        }
    }
}

#[derive(Debug)]
enum Condition {
    AccGt(i64),
    AccLt(i64),
}

impl Condition {
    fn apply(&self, acc: i64) -> bool {
        match self {
            Self::AccGt(x) => acc > *x,
            Self::AccLt(x) => acc < *x,
        }
    }
}

#[derive(Debug)]
struct Instruction {
    op: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        if let Some(condition) = &self.condition
            && !condition.apply(acc)
        {
            return acc;
        };

        self.op.apply(acc)
    }
}

fn parse_num(num_str: &str) -> i64 {
    num_str
        .parse()
        .inspect_err(|e| eprintln!("got error {e} trying to parse {num_str} as a i64"))
        .unwrap()
}

fn parse_condition(cond: &str) -> Condition {
    let (lt_or_gt, num) = cond.split_once(" ").unwrap();
    let num = parse_num(num);
    match lt_or_gt {
        ">" => Condition::AccGt(num),
        "<" => Condition::AccLt(num),
        _ => panic!("Unrecognised condition {cond}"),
    }
}

/// Parse the condition string excluding the leading space
///
/// Examples:
/// - `if acc > 10` -> Some(Condition::AccGt(10))
/// - '' -> None
fn parse_full_condition_str(cond: &str) -> Option<Condition> {
    println!("parsing cond {cond}");
    let Some((_, cond)) = cond.split_once("if acc ") else {
        println!("Couldn't split, returning");
        return None;
    };
    Some(parse_condition(cond))
}

fn parse_instruction(line: &str) -> Instruction {
    println!("parsing instruction {line}");
    let (_, rest) = line.split_once("acc = ").unwrap();

    // rest is either:
    // 1. acc + <num><maybe_cond_with_leading_space>
    // 2. num - acc<maybe_cond_with_leading_space>

    if let Some((_, num_and_maybe_cond_with_leading_space)) = rest.split_once("acc + ") {
        dbg!(num_and_maybe_cond_with_leading_space);
        match num_and_maybe_cond_with_leading_space.split_once(" ") {
            Some((num, cond_str)) => Instruction {
                op: Operation::Add(parse_num(num)),
                condition: parse_full_condition_str(cond_str),
            },
            None => {
                let num = num_and_maybe_cond_with_leading_space;
                Instruction {
                    op: Operation::Add(parse_num(num)),
                    condition: None
                }
            }
        }
    } else if let Some((num, maybe_cond_with_leading_space)) = rest.split_once(" - acc") {
        Instruction {
            op: Operation::ValSubAcc(parse_num(num)),
            condition: match maybe_cond_with_leading_space.split_once(" ") {
                Some((_, cond_str)) => parse_full_condition_str(cond_str),
                None => None,
            },
        }
    } else {
        panic!("unrecognised instruction {line}")
    }

}

fn apply_instructions(acc: i64, instructions: &[Instruction]) -> i64 {
    instructions
        .iter()
        .fold(acc, |acc, instruction| instruction.apply(acc))
}

const EXAMPLE_INPUT: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

const REAL_INPUT: &str = include_str!("input.txt");

fn main() {
    let example_instructions: Vec<Instruction> =
        EXAMPLE_INPUT.lines().map(parse_instruction).collect();
    dbg!(&example_instructions);
    let example_output = apply_instructions(2026, &example_instructions);
    println!("example output is {example_output}");

    let real_instructions: Vec<Instruction> =
        REAL_INPUT.lines().map(parse_instruction).collect();
    let real_output = apply_instructions(2026, &real_instructions);
    println!("real output is {real_output}");
}
