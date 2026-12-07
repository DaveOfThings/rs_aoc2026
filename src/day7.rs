use std::collections::{HashMap, VecDeque};
use regex::Regex;

use crate::day::{Day, Answer};

#[derive(Debug, PartialEq)]
enum Desc {
    At(isize, isize),                // For A is at 10606,13707
    Relative(isize, isize, String),  // For X is at +X,-Y from OTHER
    Between(String, String),         // For X is between OTHER1 and OTHER2
}

impl Desc {
    fn dependencies(&self) -> Vec<String> {
        let mut result = Vec::new();

        match self {
            Desc::At(_x, _y) => {
                // No dependencies to add
            }
            Desc::Relative(_x, _y, name) => {
                result.push(name.clone());
            }
            Desc::Between(name1, name2) => {
                result.push(name1.clone());
                result.push(name2.clone());
            }
        }

        result
    }
}

// A representation of the puzzle inputs.
struct Input {
    clues: HashMap<String, Desc>,
}

impl Input {
    fn read(text: &str) -> Input 
    {
        // Matches "A is at 10606,13707" with
        //   capture[1] = "A"
        //   capture[2] = "10606"
        //   capture[3] = "13707"
        let is_at_re = Regex::new("([A-Z]+) is at ([0-9]+),([0-9]+)").unwrap();

        // Matches "B is +17,-161 from A" with
        //   capture[1] = "B"
        //   capture[2] = "+17"
        //   capture[3] = "-161"
        //   capture[4] = "A"
        let from_re = Regex::new("([A-Z]+) is ([+-]?[0-9]+),([+-]?[0-9]+) from ([A-Z]+)").unwrap();

        // Matches "D is between E and B" with
        //    capture[1] = "D"
        //    capture[2] = "E"
        //    capture[3] = "B"
        let between_re = Regex::new("([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();

        let mut clues = HashMap::new();
        for line in text.lines() {
            if let Some(capture) = is_at_re.captures(line) {
                let name: String = capture[1].into();
                let x: isize = capture[2].parse().unwrap();
                let y: isize = capture[3].parse().unwrap();
                let desc = Desc::At(x, y);

                // assert!(!clues.contains_key(&name), "Two clues for the same name!");

                clues.insert(name, desc);
            }
            else if let Some(capture) = from_re.captures(line) {
                let name: String = capture[1].into();
                let x: isize = capture[2].parse().unwrap();
                let y: isize = capture[3].parse().unwrap();
                let other: String = capture[4].into();
                let desc = Desc::Relative(x, y, other);

                // assert!(!clues.contains_key(&name), "Two clues for the same name!");

                clues.insert(name, desc);
            }
            else if let Some(capture) = between_re.captures(line) {
                let name: String = capture[1].into();
                let other1: String = capture[2].into();
                let other2: String = capture[3].into();
                let desc = Desc::Between(other1, other2);

                // assert!(!clues.contains_key(&name), "Two clues for the same name!");

                clues.insert(name, desc);
            }
            else {
                panic!("Input line parsing failed.");
            }
        }

        Input { clues }
    }

    // This resolver uses a strategy of starting with what we want to know, 
    fn resolve(&self, name: &str) -> (isize, isize) {
        // nodes we know the locations of
        let mut known: HashMap<String, (isize, isize)> = HashMap::new();

        // Initialize known with all clues with "at" form
        for (name, desc) in &self.clues {
            if let Desc::At(x, y) = desc {
                println!("We know {name}");
                known.insert(name.into(), (*x, *y));
            }
        }

        // create a stack of nodes to evaluate, push the thing we are looking for onto it.
        let mut to_find: VecDeque<String> = VecDeque::new();
        println!("Pushing {name}");
        to_find.push_back(name.into());

        while let Some(name) = to_find.pop_back() {
            println!("Peeked at {name}");
            // If this is now known, skip it.
            if known.contains_key(&name) {
                println!("   We know it already.");
                continue;
            }

            // Check what this depends on
            let clue = &self.clues[&name];
            let dependencies = clue.dependencies();
            let mut more_unknowns = false;
            for dep in dependencies {
                if !known.contains_key(&dep) {
                    if !more_unknowns {
                        to_find.push_back(name.clone());
                    }
                    println!("Pushing {dep}");
                    to_find.push_back(dep);
                    more_unknowns = true;
                }
            }

            if !more_unknowns {
                // We can evalute name now
                let clue = &self.clues[&name];
                let coord = match clue {
                    Desc::At(x, y) => {
                        (*x, *y)
                    }
                    Desc::Relative(x, y, name) => {
                        let coord = known.get(name).unwrap();
                        (coord.0+x, coord.1+y)
                    }
                    Desc::Between(name1, name2) => {
                        let (x1, y1) = known.get(name1).unwrap();
                        let (x2, y2) = known.get(name2).unwrap();
                        ((x1+x2)/2, (y1+y2)/2)
                    }
                };

                println!("We now know {name} (popping)");
                known.insert(name.into(), coord);
            }
        }

        // With the to_find list now empty, we should know the original value
        println!("We should now know {name}");
        known[name.into()]

    }


}

pub struct Day7 {
}

impl Day7 {
    pub const fn new() -> Self {
        Self { }
    }
}

impl Day for Day7 {

    // Compute Part 1 solution
    fn part1(&self, text: &str) -> Answer {
        let input = Input::read(text);

        let (x, y) = input.resolve("SHOVEL");

        Answer::String(format!("{x},{y}"))
    }

    fn part2(&self, _text: &str) -> Answer {
        /* This doesn't work and I'm going to have to rework a lot of stuff to fix it!
        let input = Input::read(text);

        let (x, y) = input.resolve("X");

        Answer::String(format!("{x},{y}"))
        */

        Answer::None
    }
}

#[cfg(test)]
mod test {

    use crate::day7::{Day7, Input, Desc};
    use crate::day::{Day, Answer};
    
    const EXAMPLE1: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    // Read part 1 example and confirm inputs
    fn test_read_part1() {
        let input = Input::read(EXAMPLE1);
                
        assert_eq!(input.clues.len(), 8);
        assert_eq!(input.clues["A"], Desc::At(10606,13707));
        assert_eq!(input.clues["B"], Desc::Relative(17,-161,"A".into()));
        assert_eq!(input.clues["SHOVEL"], Desc::Between("F".into(), "C".into()));
    }

    #[test]
    fn test_resolve() {
        let input = Input::read(EXAMPLE1);

        assert_eq!(input.resolve("A"), (10606,13707));  // from "is at"
        println!("--------------------");
        assert_eq!(input.resolve("B"), (10623,13546));  // from "from"
        println!("--------------------");
        assert_eq!(input.resolve("D"), (10501, 13717)); // from "between" and needs inference
        println!("--------------------");
        assert_eq!(input.resolve("C"), (10410, 13777));
        println!("--------------------");
        assert_eq!(input.resolve("SHOVEL"), (10185,13797)); 
    }

    #[test]
    // Compute part 1 result on example 1 and confirm expected value.
    fn test_part1() {
        // Based on the example in part 1.
        let d: Day7 = Day7::new();
        assert_eq!(d.part1(EXAMPLE1), Answer::String("10185,13797".into()));
    }


    #[test]
    // Compute part 2 result on example 2 and confirm expected value.
    fn test_part2() {
        // Based on the example in part 2.
        let d: Day7 = Day7::new();
        assert_eq!(d.part2(EXAMPLE1), Answer::None);
    }
    
}
