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
                let max_side = min(height-y-1, width-x-1);
                for side in 1..=max_side {
                    if forest[y][x] && forest[y+side][x] && forest[y][x+side] && forest[y+side][x+side] {
                        squares += 1;
                    }
                }
            }
        }

        squares
    }

    fn squares_diag(&self) -> usize {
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
                let max_side = min(height-y-1, width-x-1);
                for side in 1..=max_side {
                    // max slant is minimum of 
                    //     height-1-y-side (so that y+side+slant <= height-1)
                    //     x               (so that x-slant >= 0)
                    //                  
                    //     
                    let max_slant = min((height-1)-y-side, x);
                    for slant in 0..=max_slant {
                        if forest[y][x] && forest[y+side][x-slant] && forest[y+slant][x+side] && forest[y+side+slant][x+side-slant] {
                            squares += 1;
                        }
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
        let input = Input::read(text);

        Answer::Numeric(input.squares_diag())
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

    const TEST_CASES_PART1: [(&str, usize); 10] = [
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

    const EX2_1_1: &str = "\
#...#
.....
.....
.....
#...#
";

    const EX2_2_1: &str = "\
.#...
....#
.....
#....
...#.
";

    const EX2_3_1: &str = "\
..#..
.....
#...#
.....
..#..
";

    const EX2_4_1: &str = "\
....#..
.......
#......
.......
......#
.......
..#....
";

    const EX2_5_6: &str = "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";

    const EX2_6_6: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    const EX2_7_5: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";

    const EX2_8_196: &str = "\
#######
#######
#######
#######
#######
#######
#######
";

    const TEST_CASES_PART2: [(&str, usize); 8] = [
        (EX2_1_1, 1),
        (EX2_2_1, 1),
        (EX2_3_1, 1),
        (EX2_4_1, 1),
        (EX2_5_6, 6),
        (EX2_6_6, 6),
        (EX2_7_5, 5),
        (EX2_8_196, 196),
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
        for (text, squares) in &TEST_CASES_PART1 {
            let input = Input::read(text);
            assert_eq!(input.squares(), *squares);
        }
    }

    #[test]
    fn test_squares_diag() {
        for (text, squares) in TEST_CASES_PART2.iter() {
            let input = Input::read(text);
            assert_eq!(input.squares_diag(), *squares);
        }
    }

    #[test]
    // Compute part 1 result on example 1 and confirm expected value.
    fn test_part1() {
        // Based on the example in part 1.
        let d: Day3 = Day3::new();
        for (text, squares) in &TEST_CASES_PART1 {
            assert_eq!(d.part1(text), Answer::Numeric(*squares));   
        }
    }


    #[test]
    // Compute part 2 result on example 2 and confirm expected value.
    fn test_part2() {
        // Based on the example in part 2.
        let d: Day3 = Day3::new();
        for (text, squares) in &TEST_CASES_PART2 {
            assert_eq!(d.part2(text), Answer::Numeric(*squares));   
        }
    }
    
}
