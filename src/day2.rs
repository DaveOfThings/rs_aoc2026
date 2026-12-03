use crate::day::{Day, Answer};

// A representation of the puzzle inputs.
struct Input {
    program: Vec<char>,
}

impl Input {
    fn read(text: &str) -> Input 
    {
        let mut program = Vec::new();
        for line in text.lines() {
            // Process a line
            for c in line.chars() {
                if "roygbv".contains(c) {
                    program.push(c);
                }
            }
            break;  // just one line.
        }

        Input { program }
    }

    fn code_for(c: char) -> usize {
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid character in program"),
        }
    }

    fn path_len(path: Vec<char>) -> usize {
        let mut len: usize = 0;
        let mut current_code = 0;

        for c in path {
            let next_code = Self::code_for(c);
            let mut distance = 6 + next_code - current_code;
            if distance > 6 { 
                distance -= 6; 
            }

            len += distance;
            current_code = next_code;
        }

        len
    }

    fn max_len(&self) -> usize {
        let mut num_code = [0; 6];  // how many of each code
        let mut len = 0;

        // Count how many we have of each code
        for c in &self.program {
            let next_code = Self::code_for(*c);
            num_code[next_code] += 1;
        }

        let mut initial_segments: Vec<char> = Vec::new();

        for c in "rvbgyo".chars() {
            let code = Self::code_for(c);
            if num_code[code] > 0 {
                initial_segments.push(c);  // Add that first step to initial_segments
                len += 6 * (num_code[code]-1);   // Add length of additional steps to total
            }
        }

        let initial_len = Self::path_len(initial_segments);

        // Total length is all full-size steps plus initial segments to get to those full-size ones.
        len + initial_len
    }
}

pub struct Day2 {
}

// Day 2
impl Day2 {
    pub const fn new() -> Self {
        Self { }
    }
}

impl Day for Day2 {

    // Compute Part 1 solution
    fn part1(&self, text: &str) -> Answer {
        let input = Input::read(text);

        Answer::Numeric(Input::path_len(input.program))
    }

    fn part2(&self, text: &str) -> Answer {
        let input = Input::read(text);

        Answer::Numeric(input.max_len())
    }
}

#[cfg(test)]
mod test {

    use crate::day2::{Day2, Input};
    use crate::day::{Day, Answer};
    
    const EXAMPLE1: &str = "roygbv\n";
    const EXAMPLE2: &str = "vbgyor\n";
    const EXAMPLE3: &str = "vvvvvv\n";

    const EXAMPLE4: &str = "rybryb";
    const EXAMPLE5: &str = "vrvbvg";
    const EXAMPLE6: &str = "groovyyoyo";
    const EXAMPLE7: &str = "roygbvroygbvroygbv";

    #[test]
    // Read part 1 example and confirm inputs
    fn test_read_part1() {
        let input = Input::read(EXAMPLE1);
        assert_eq!(input.program.len(), 6);
        assert_eq!(input.program[1], 'o');

        let input = Input::read(EXAMPLE2);
        assert_eq!(input.program.len(), 6);
        assert_eq!(input.program[1], 'b');

        let input = Input::read(EXAMPLE3);
        assert_eq!(input.program.len(), 6);
        assert_eq!(input.program[1], 'v');
    }

    #[test]
    fn test_path_len() {
        let input = Input::read(EXAMPLE1);
        assert_eq!(Input::path_len(input.program), 11);

        let input = Input::read(EXAMPLE2);
        assert_eq!(Input::path_len(input.program), 30);

        let input = Input::read(EXAMPLE3);
        assert_eq!(Input::path_len(input.program), 35);
    }

      #[test]
    fn test_max_len() {
        let input = Input::read(EXAMPLE4);
        assert_eq!(input.max_len(), 32);

        let input = Input::read(EXAMPLE5);
        assert_eq!(input.max_len(), 33);

        let input = Input::read(EXAMPLE6);
        assert_eq!(input.max_len(), 55);

        let input = Input::read(EXAMPLE7);
        assert_eq!(input.max_len(), 103);
    }

    #[test]
    // Compute part 1 result on examples 1-3 and confirm expected value.
    fn test_part1() {
        // Based on the example in part 1.
        let d: Day2 = Day2::new();
        assert_eq!(d.part1(EXAMPLE1), Answer::Numeric(11));
        assert_eq!(d.part1(EXAMPLE2), Answer::Numeric(30));
        assert_eq!(d.part1(EXAMPLE3), Answer::Numeric(35));
    }


    #[test]
    // Compute part 2 result on examples 4-7 and confirm expected value.
    fn test_part2() {
        // Based on the example in part 2.
        let d: Day2 = Day2::new();
        assert_eq!(d.part2(EXAMPLE4), Answer::Numeric(32));
        assert_eq!(d.part2(EXAMPLE5), Answer::Numeric(33));
        assert_eq!(d.part2(EXAMPLE6), Answer::Numeric(55));
        assert_eq!(d.part2(EXAMPLE7), Answer::Numeric(103));
    }
    
}
