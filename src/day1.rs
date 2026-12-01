use std::collections::HashMap;

use crate::day::{Day, Answer};

// A representation of the puzzle inputs.
struct Input {
    ids: Vec<usize>,
}

impl Input {
    fn read(text: &str) -> Input 
    {
        let mut ids = Vec::new();
        for line in text.lines() {
            // Process a line
            let id = line.parse().unwrap();
            ids.push(id);
        }

        Input { ids }
    }

    // Make map of id -> count
    fn freq(&self) -> HashMap<usize, usize> {
        let mut map = HashMap::new();

        for id in &self.ids {
            let freq = map.entry(*id).or_insert(0);
            *freq += 1;
        }

        map
    }

    fn most_freq(&self) -> (usize, usize, usize) {
        let freq_map = self.freq();
        let mut by_freq: Vec<(usize, usize)> = freq_map.iter().map(|(k, v)| { (*v, *k) }).collect();
        by_freq.sort();
        let len = by_freq.len();
        (by_freq[len-3].1, by_freq[len-2].1, by_freq[len-1].1)
    }

    fn least_freq(&self) -> (usize, usize, usize) {
        let freq_map = self.freq();
        let mut by_freq: Vec<(usize, usize)> = freq_map.iter().map(|(k, v)| { (*v, *k) }).collect();
        by_freq.sort();
        (by_freq[0].1, by_freq[1].1, by_freq[2].1)
    }
}

pub struct Day1 {
}

// Day1
impl Day1 {
    pub const fn new() -> Self {
        Self { }
    }
}

impl Day for Day1 {

    // Compute Part 1 solution
    fn part1(&self, text: &str) -> Answer {
        let input = Input::read(text);

        let ids = input.most_freq();
        let factor = ids.0 * ids.1 * ids.2;

        Answer::Numeric(factor)
    }

    fn part2(&self, text: &str) -> Answer {
        let input = Input::read(text);

        let ids = input.least_freq();
        let factor = ids.0 * ids.1 * ids.2;

        Answer::Numeric(factor)
    }
}

#[cfg(test)]
mod test {

    use crate::day1::{Day1, Input};
    use crate::day::{Day, Answer};
    
    const EXAMPLE1: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    // Read part 1 example and confirm inputs
    fn test_read_part1() {
        let input = Input::read(EXAMPLE1);
                
        assert_eq!(input.ids.len(), 21);
        assert_eq!(input.ids[0], 57);
        assert_eq!(input.ids[2], 55);
    }

    #[test]
    // Compute part 1 result on example 1 and confirm expected value.
    fn test_part1() {
        // Based on the example in part 1.
        let d: Day1 = Day1::new();
        assert_eq!(d.part1(EXAMPLE1), Answer::Numeric(186276));
    }


    #[test]
    // Compute part 2 result on example 2 and confirm expected value.
    fn test_part2() {
        // Based on the example in part 2.
        let d: Day1 = Day1::new();
        assert_eq!(d.part2(EXAMPLE1), Answer::Numeric(193050));
    }
    
}
