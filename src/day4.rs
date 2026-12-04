use crate::day::{Day, Answer};

#[derive(Debug, PartialEq, Clone, Copy)]
enum Color {
    R, O, Y, G, B, V, Any
}

// A representation of the puzzle inputs.
struct Input {
    stripes: Vec<Vec<Color>>,
}

impl Input {
    fn to_v(line: &str) -> Vec<Color> {
        let mut stripe = Vec::new();
        for c in line.chars() {
            match c {
                'r' => stripe.push(Color::R),
                'o' => stripe.push(Color::O),
                'y' => stripe.push(Color::Y),
                'g' => stripe.push(Color::G),
                'b' => stripe.push(Color::B),
                'v' => stripe.push(Color::V),
                '?' => stripe.push(Color::Any),
                _ => (),  // Ignore anything else
            }
        }

        stripe
    }

    fn read(text: &str) -> Input 
    {
        let mut stripes = Vec::new();
        for line in text.lines() {
            // Process a line
            let stripe = Self::to_v(line);
            stripes.push(stripe);
        }

        Input { stripes }
    }
}

pub struct Day4 {
}

impl Day4 {
    pub const fn new() -> Self {
        Self { }
    }
}

impl Day4 {
    fn instr_len(input: &Vec<Color>) -> usize {
        let mut out = Vec::new();

        // Try instructions of length 1, 2, ... until a solution is found
        'outer:
        for len in 1..input.len()+1 {
            // Reset to all Any color and add one more for this iteration
            out.iter_mut().for_each(|elt| {*elt = Color::Any;});
            out.push(Color::Any);

            // Go through input, mapping each determined color to its place in
            // the output.  If a conflict is found, go to the next output length.
            for (index, in_color) in input.iter().enumerate() {
                if *in_color == Color::Any {
                    // This doesn't put any constraint on the output
                    continue;
                }

                let out_index = index % len;
                if out[out_index] == *in_color {
                    // It's already the right color, no problem.
                }
                else if out[out_index] == Color::Any {
                    // We can assign this position to the needed color
                    out[out_index] = *in_color;
                }
                else {
                    // We have a mismatch at this position, restart outer loop
                    continue 'outer;
                }
            } 

            // At this point out satisfies input
            break;
        }

        // println!("Solved {input:?} with {out:?}");

        out.len()
    }
}

impl Day for Day4 {

    // Compute Part 1 solution
    fn part1(&self, text: &str) -> Answer {
        let input = Input::read(text);
        let sum: usize = input.stripes.iter()
            .map(|input| {
                Day4::instr_len(input)
            })
            .sum();

        Answer::Numeric(sum)
    }

    fn part2(&self, text: &str) -> Answer {
        let _input = Input::read(text);

        Answer::None
    }
}

#[cfg(test)]
mod test {

    use crate::day4::{Day4, Input, Color};
    use crate::day::{Day, Answer};
    
    const EXAMPLE1: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    #[test]
    // Read part 1 example and confirm inputs
    fn test_read_part1() {
        let input = Input::read(EXAMPLE1);
                
        assert_eq!(input.stripes.len(), 6);
        assert_eq!(input.stripes[0][0], Color::R);
        assert_eq!(input.stripes[0][1], Color::G);
        assert_eq!(input.stripes[0][2], Color::B);
        assert_eq!(input.stripes[1][0], Color::Any);
    }

    #[test]
    fn test_instr_len() {
        assert_eq!(Day4::instr_len(&Input::to_v("rgbrgbrgbr")), 3);
        assert_eq!(Day4::instr_len(&Input::to_v("?rv")), 2);
        assert_eq!(Day4::instr_len(&Input::to_v("o??v???y")), 5);
        assert_eq!(Day4::instr_len(&Input::to_v("??bg?v??")), 4);
        assert_eq!(Day4::instr_len(&Input::to_v("??b?????")), 1);
        assert_eq!(Day4::instr_len(&Input::to_v("???")), 1);
    }

    #[test]
    // Compute part 1 result on example 1 and confirm expected value.
    fn test_part1() {
        // Based on the example in part 1.
        let d: Day4 = Day4::new();
        assert_eq!(d.part1(EXAMPLE1), Answer::Numeric(16));
    }


    #[test]
    // Compute part 2 result on example 2 and confirm expected value.
    fn test_part2() {
        // Based on the example in part 2.
        let d: Day4 = Day4::new();
        assert_eq!(d.part2(EXAMPLE1), Answer::None);
    }
    
}
