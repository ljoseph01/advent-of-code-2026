#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Colour {
    Red = b'r',
    Orange = b'o',
    Yellow = b'y',
    Green = b'g',
    Blue = b'b',
    Violet = b'v',
}

impl Colour {
    fn to_index(self) -> i32 {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5,
        }
    }
}

impl TryFrom<u8> for Colour {
    type Error = u8;

    fn try_from(b: u8) -> Result<Self, Self::Error> {
        Ok(match b {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            other => return Err(other),
        })
    }
}

impl TryFrom<char> for Colour {
    type Error = char;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        u8::try_from(c)
            .ok()
            .and_then(|b| Colour::try_from(b).ok())
            .ok_or(c)
    }
}

fn run_program(program: &[u8]) -> i32 {
    let mut distance = 0;
    let mut current_colour = Colour::Red;
    for instruction in program {
        let next_colour =
            Colour::try_from(*instruction).expect("Couldn't convert instruction to colour");
        let this_distance = match (next_colour.to_index() - current_colour.to_index()).rem_euclid(6)
        {
            0 => 6,
            x => x,
        };

        distance += this_distance;
        current_colour = next_colour;
    }
    distance
}

fn get_max_distance_from_counts_per_colour(counts: [i32; 6]) -> i32 {
    let mut total = 0;
    let mut current_index = Colour::Red.to_index();
    for i in [0, 5, 4, 3, 2, 1] {
        let count = counts[i];
        if count == 0 { continue; }

        let distance_for_first_step = match ((i as i32) - current_index).rem_euclid(6) {
            0 => 6,
            x => x,
        };
        total += distance_for_first_step + 6 * (count - 1);
        println!("Visiting {count} at index {i} ({distance_for_first_step} for first step plus {count} * 6)");
        current_index = i as i32;

    }
    total
}

fn get_counts_per_colour(input: &[u8]) -> [i32; 6] {
    let mut counts_per_colour: [i32; 6] = [0; 6];
    for letter in input {
        let colour = Colour::try_from(*letter).expect("Bad input");
        counts_per_colour[colour.to_index() as usize] += 1;
    }
    counts_per_colour
}

const MY_INPUT: &[u8] = b"bbvrgrbgogrbvrbgbrrbgogbvgbvrgvgbvrgovboggrovvvgvrgvrvogrrrbvgrbrggbbvbrgbgvvrrogvvobvgggrbogvvvbororobvgggbgbgrogvrgvvggbbvvbrggbgvgvggbovgbrrvrgrgggrgbrgbgbgobvbvvbbbbgbvgvrrrgrgrgrbggobbgbgvbvgrbgbrbvrovvvvbroobgvbbogovgroogbvgrvrgggvrroobgvbbgvorgvgogbobgobvvgoggrbrgbrgbgbbgogbvgrobbbvgvvgvrgbrbgbgvggrrbrovgggbrbvrgborrggvbbvbgbvrgvbvrbgggbrovgbobbvgrvbboggrrrbbrborovogvrrbororgvbrbobgovbbbvrbogvbogvgvbrorbbrbbggrogggbrgobbrggoogrogvrbvvrgvgvgggbvovobrvggvggbrbggrvboorbborbbggbrgggvgvgbogbbrogvbrggvrogrvvgvgbbvovgrgbgbgvvgvrvrbbrggbgvbbvbbbrbvborrbvvrgbrorbvvrvggboogbrvorbbovbgrrggbrvogvgvggbvbvgorggggrvrvvogbvorgvgbgggvggrgovbvgrvboovgovbbgorgovgbgoboggrvvvbgbvvvvvbbogvrbrvogrbrgvggrrrgbvgbbgrgbbggbrbgvrbgorbvbvgvgbbobrbbbobgvvvogvvvrbrgvvbgbbgogrgrgggvrrogbrbrrrbrrgbvrvbvrvovbvgbbbbgggggvbgbvgrgbbvbvgrgvrovvgvrggvvgvboborbrbobgbrbggbvrvgogbbgggvbvbvbbbrggbggvbrvbgrrbvgvgbgoogbgrrgrgrvrrvgrbbbggvvbbobobvvoobrrvvvvbrbbogrvoobogbgorvbgrbgbvbgvvvobrbbgvgborrobrrgbbrogvorggborbrgvogvrobv";

fn main() {
    for example in [b"roygbv", b"vbgyor", b"vvvvvv"] {
        let answer = run_program(example);
        println!("Distance for example {example:?} is {answer}");
    }
    let answer = run_program(MY_INPUT);
    println!("Distance for MY_INPUT is {answer}");

    for example in [
        b"vrvbvg" as &[u8], b"groovyyoyo", b"roygbvroygbvroygbv"
    ] {
        let counts = get_counts_per_colour(example);
        let answer = get_max_distance_from_counts_per_colour(counts);
        println!("Max distance for input {example:?} is {answer}")
    }
    let counts = get_counts_per_colour(MY_INPUT);
    let answer = get_max_distance_from_counts_per_colour(counts);
    println!("Max distance for MY_INPUT is {answer}")
}
