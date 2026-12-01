use crate::day::{Day, Answer};

// A representation of the puzzle inputs.
struct Input {
    _dummy: Vec<usize>,
}

impl Input {
    fn read(text: &str) -> Input 
    {
        let mut _dummy = Vec::new();
        for line in text.lines() {
            // Process a line
            let id = line.parse().unwrap();
            _dummy.push(id);
        }

        Input { _dummy }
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
        let _input = Input::read(text);

        Answer::None
    }

    fn part2(&self, text: &str) -> Answer {
        let _input = Input::read(text);

        Answer::None
    }
}

#[cfg(test)]
mod test {

    use crate::day2::{Day2, Input};
    use crate::day::{Day, Answer};
    
    const EXAMPLE1: &str = "\
1
2
3
";

    #[test]
    // Read part 1 example and confirm inputs
    fn test_read_part1() {
        let input = Input::read(EXAMPLE1);
                
        assert_eq!(input._dummy.len(), 3);
        assert_eq!(input._dummy[0], 1);
        assert_eq!(input._dummy[2], 3);
    }

    #[test]
    // Compute part 1 result on example 1 and confirm expected value.
    fn test_part1() {
        // Based on the example in part 1.
        let d: Day2 = Day2::new();
        assert_eq!(d.part1(EXAMPLE1), Answer::None);
    }


    #[test]
    // Compute part 2 result on example 2 and confirm expected value.
    fn test_part2() {
        // Based on the example in part 2.
        let d: Day2 = Day2::new();
        assert_eq!(d.part2(EXAMPLE1), Answer::None);
    }
    
}
