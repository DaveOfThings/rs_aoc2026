use crate::day::{Day, Answer};

// The colors on the stripes
#[derive(Debug, PartialEq, Clone, Copy)]
enum Color {
    R, O, Y, G, B, V, Any
}

// A representation of the puzzle inputs.
struct Input {
    stripes: Vec<Vec<Color>>,
}

impl Input {
    // Convert a line of text into a vector of colors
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

    // Create the input struct based on input text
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

    // Return the concatenation of all the codes for part 2.
    fn long_code(&self) -> Vec<Color> {
        let mut long_code = Vec::new();

        self.stripes.iter()
            .for_each(|stripe| {
                stripe.iter()
                    .for_each(|color| {
                        long_code.push(*color);
                    });
            });

        long_code
    }
}

pub struct Day4 {
}

// Day 4 puzzle logic
impl Day4 {
    pub const fn new() -> Self {
        Self { }
    }

    // Determine min length of instruction for the given input stripe
    fn instr_len(input: &Vec<Color>) -> usize {
        let mut out = Vec::new();

        // Try instructions of length 1, 2, ... until a solution is found
        'outer:
        for len in 1..input.len()+1 {
            // Reset output candidate to all 'Any' color and add one more for this iteration
            out.iter_mut().for_each(|elt| {*elt = Color::Any;});
            out.push(Color::Any);

            // Go through input, mapping each determined color to its place in
            // the output.  If a conflict is found, go to the next output length.
            for (index, in_color) in input.iter().enumerate() {
                if *in_color == Color::Any {
                    // This doesn't put any constraint on the output
                    continue;
                }

                // Check whether the current output conflicts with this input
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

        // Sum up lengths of all instructions
        let sum: usize = input.stripes.iter()
            .map(|input| {
                Day4::instr_len(input)
            })
            .sum();

        Answer::Numeric(sum)
    }

    fn part2(&self, text: &str) -> Answer {
        let input = Input::read(text);

        // Get the concatenation of all codes and find the instruction length for it.
        let long_code = input.long_code();
        let len = Day4::instr_len(&long_code);

        Answer::Numeric(len)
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

    const EXAMPLE2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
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
    fn test_concat() {
        let input = Input::read(EXAMPLE1);

        assert_eq!(input.long_code().len(), 40);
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
        assert_eq!(d.part2(EXAMPLE2), Answer::Numeric(16));
    }
    
}
