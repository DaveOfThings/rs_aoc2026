use std::cmp::min;

use crate::day::{Day, Answer};

// A representation of the puzzle inputs.
struct Input {
    lines: Vec<String>,
}

impl Input {
    fn read(text: &str) -> Input 
    {
        let mut lines = Vec::new();
        for line in text.lines() {
            // Process a line
            lines.push(line.to_string());
        }

        Input { lines }
    }

    fn squares(&self) -> usize {
        // Determine height and width of this forest
        let height = self.lines.len();
        let width = self.lines[0].len();

        // Create a Vec<Vec<bool>> representation of the forest
        let mut forest: Vec<Vec<bool>> = Vec::new();
        for (y, line) in self.lines.iter().enumerate() {
            let mut row = Vec::new();
            for (x, c) in line.chars().enumerate() {
                match c {
                    '#' => {
                        row.push(true);
                    }
                    '.' => {
                        row.push(false);
                    }
                    _ => {
                        panic!("Unexpected character at line:{y}, col:{x}");
                    }
                };
            }
            forest.push(row);
        }

        // Check all possible squares in a forest this size, counting them
        let mut squares = 0;
        for y in 0..height-1 {
            for x in 0..width-1 {
                let max_side = min(height-y, width-x);
                for side in 1..max_side {
                    if forest[y][x] && forest[y+side][x] && forest[y][x+side] && forest[y+side][x+side] {
                        squares += 1;
                    }
                }
            }
        }

        squares
    }
}

pub struct Day3 {
}

// Day 3
impl Day3 {
    pub const fn new() -> Self {
        Self { }
    }
}

impl Day for Day3 {

    // Compute Part 1 solution
    fn part1(&self, text: &str) -> Answer {
        let input = Input::read(text);

        Answer::Numeric(input.squares())
    }

    fn part2(&self, text: &str) -> Answer {
        let _input = Input::read(text);

        Answer::None
    }
}

#[cfg(test)]
mod test {

    use crate::day3::{Day3, Input};
    use crate::day::{Day, Answer};
    
    const EX1_1: &str = "\
#...#
.....
.....
.....
#...#
";

    const EX2_1: &str = "\
.#..#
.....
.....
.#..#
.....
";

    const EX3_1: &str = "\
.....
.....
.##..
.##..
.....
";

    const EX4_1: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";

    const EX5_2: &str = "\
#..#
.##.
.##.
#..#
";

    const EX6_2: &str = "\
#...#
.....
..#.#
.....
#.#.#
";

    const EX7_2: &str = "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";

    const EX8_2: &str = "\
.##..
.##.#
.....
#.##.
..##.
";

    const EX9_5: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";

    const EX10_30: &str = "\
#####
#####
#####
#####
#####
";

    const TEST_CASES: [(&str, usize); 10] = [
        (EX1_1, 1),
        (EX2_1, 1),
        (EX3_1, 1),
        (EX4_1, 1),
        (EX5_2, 2),
        (EX6_2, 2),
        (EX7_2, 2),
        (EX8_2, 2),
        (EX9_5, 5),
        (EX10_30, 30),
    ];


    #[test]
    // Read part 1 example and confirm inputs
    fn test_read_part1() {
        let input = Input::read(EX1_1);
                
        assert_eq!(input.lines.len(), 5);
        assert_eq!(input.lines[0].len(), 5);
        assert_eq!(input.lines[4].len(), 5);
    }

    #[test]
    fn test_squares() {
        for (text, squares) in &TEST_CASES {
            let input = Input::read(text);
            assert_eq!(input.squares(), *squares);
        }
    }

    #[test]
    // Compute part 1 result on example 1 and confirm expected value.
    fn test_part1() {
        // Based on the example in part 1.
        let d: Day3 = Day3::new();
        for (text, squares) in &TEST_CASES {
            assert_eq!(d.part1(text), Answer::Numeric(*squares));   
        }
    }


    #[test]
    // Compute part 2 result on example 2 and confirm expected value.
    fn test_part2() {
        // Based on the example in part 2.
        let d: Day3 = Day3::new();
        assert_eq!(d.part2(EX1_1), Answer::None);
    }
    
}
