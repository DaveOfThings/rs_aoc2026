
use std::collections::HashMap;

use crate::day::{Day, Answer};
use regex::Regex;
use queues::{Queue, IsQueue};

// An operation
#[derive(Debug, PartialEq)]
enum Op {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Op {
    // Parse an input operation (with the square brackets already stripped, e.g. "*7")
    fn from_str(s: &str) -> Op {
        let append_re = Regex::new(r"^([0-9])$").unwrap();
        let multiply_re = Regex::new(r"^\*([0-9])$").unwrap();
        let divide_re = Regex::new(r"^/([0-9])$").unwrap();
        let replace_re = Regex::new(r"^([0-9])->([0-9])$").unwrap();
        let octal_re = Regex::new(r"^oct$").unwrap();
        let backspace_re = Regex::new(r"^bksp$").unwrap();

        if let Some(captures) = append_re.captures(s) {
            let operand = captures[1].parse::<usize>().unwrap();
            Op::Append(operand)
        } 
        else if let Some(captures) = multiply_re.captures(s) {
            let operand = captures[1].parse::<usize>().unwrap();
            Op::Multiply(operand)
        }
        else if let Some(captures) = divide_re.captures(s) {
            let operand = captures[1].parse::<usize>().unwrap();
            Op::Divide(operand)
        }
        else if let Some(captures) = replace_re.captures(s) {
            let operand1 = captures[1].parse::<usize>().unwrap();
            let operand2 = captures[2].parse::<usize>().unwrap();
            Op::Replace(operand1, operand2)
        }
        else if let Some(_captures) = octal_re.captures(s) {
            Op::Octal
        }
        else if let Some(_captures) = backspace_re.captures(s) {
            Op::Backspace
        }
        else {
            panic!("Unrecognized operation pattern.");
        }
    }

    // Perform the operation on some in put value, produce the output.
    fn eval(&self, input: usize) -> usize {

        // Compute <computed> from <input> according to the operation type.
        let computed = match self {
            Op::Append(d) => {
                input*10 + d
            }
            Op::Multiply(d) => {
                input * d
            }
            Op::Divide(d) => {
                input / d
            }
            Op::Replace(d1, d2) => {
                let mut start = input;
                let mut finish = 0;
                let mut place = 1;
                loop {
                    // strip off the low digit from the input
                    let mut low_digit = start % 10;
                    start /= 10;

                    // if it matches, replace it
                    if low_digit == *d1 {
                        low_digit = *d2;
                    }

                    // put this digit into the output value in the right place
                    finish += low_digit * place;

                    // move up to the next digit place
                    place *= 10;

                    if start == 0 { break; }
                }

                finish
            }
            Op::Octal => {
                let mut start = input;
                let mut finish = 0;
                let mut place = 1;
                while start > 0 {
                    // Get the lowest position octal digit
                    let low_digit = start % 8;
                    start /= 8;

                    // Put it in the result
                    finish += low_digit * place;
                    place *= 10;
                }

                finish
            }
            Op::Backspace => {
                input / 10
            }
        };

        // Part 2 twist: We can only output 4 digits, don't let it change if result is > 9999
        if computed > 9999 {
            // stick with original input
            input
        }
        else {
            // output new value
            computed
        }
    }
}

// A representation of the puzzle inputs.
struct Input {
    operations: Vec<Op>,
}

impl Input {
    // Create Input struct from text input
    fn read(text: &str) -> Input 
    {
        let op_re = Regex::new(r"\[([^\]]+)\]").unwrap();
        let mut operations = Vec::new();
        for line in text.lines() {
            // Process a line
            // println!("Proccessing {line}");
            op_re.captures_iter(line)
                .for_each(|captures| {
                    // println!("Operation: {}", &captures[0]);
                    let op = Op::from_str(&captures[1]);
                    operations.push(op);
                });
        }

        Input { operations }
    }
}

pub struct Day5 {
}

impl Day5 {
    pub const fn new() -> Self {
        Self { }
    }

    // Calculate sum of all values reachable from 0 in up to max_steps steps.
    // If max_steps is None, there's no limit on the number of steps.
    fn sum_reachable(input: &Input, max_steps: Option<usize>) -> usize {
        // All numeric values reached and how many steps it took
        let mut reached: HashMap<usize, usize> = HashMap::new();  // number -> steps to reach it.

        // Numeric values still to explore and how many steps it took to reach them.
        let mut to_explore: Queue<(usize, usize)> = Queue::new();   // (number, steps to reach)

        // Initialize with the knowledge that we can reach 0 in 0 steps
        reached.insert(0, 0);
        to_explore.add((0, 0)).unwrap();

        // Start popping from the to_explore fifo and adding new things to reached.
        while let Ok((n, steps)) = to_explore.remove() {
            // Try each operation on this
            for op in &input.operations {
                let result = op.eval(n);
                if !reached.contains_key(&result) {
                    // Record a new value reached in steps+1 steps
                    reached.insert(result, steps+1);

                    // If we have steps to go further, add to exploration list
                    match max_steps {
                        Some(limit) => {
                            if steps+1 < limit {
                                to_explore.add((result, steps+1)).unwrap();
                            }
                        }
                        None => {
                            // No limit on steps
                            to_explore.add((result, steps+1)).unwrap();
                        }
                    }
                }
            }
        }

        // Sum up all the values reached
        reached.keys().sum()
    }
}

impl Day for Day5 {

    // Compute Part 1 solution
    fn part1(&self, text: &str) -> Answer {
        let input = Input::read(text);

        Answer::Numeric(Self::sum_reachable(&input, Some(3)))
    }

    // Compute Part 2 solution
    fn part2(&self, text: &str) -> Answer {
        let input = Input::read(text);

        Answer::Numeric(Self::sum_reachable(&input, None))
    }
}

#[cfg(test)]
mod test {

    use crate::day5::{Day5, Input, Op};
    use crate::day::{Day, Answer};
    
    // Example input from the problem statement
    const EXAMPLE1: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    // Read part 1 example and confirm inputs
    fn test_read_part1() {
        let input = Input::read(EXAMPLE1);
                
        assert_eq!(input.operations.len(), 6);
        assert_eq!(input.operations[0], Op::Append(9));
        assert_eq!(input.operations[1], Op::Multiply(9));
        assert_eq!(input.operations[2], Op::Divide(2));
        assert_eq!(input.operations[3], Op::Replace(1, 9));
        assert_eq!(input.operations[4], Op::Octal);
        assert_eq!(input.operations[5], Op::Backspace);
    }

    // Verify that parsing operations works properly
    #[test]
    fn test_op_parse() {
        assert_eq!(Op::from_str("7"), Op::Append(7));
        assert_eq!(Op::from_str("*7"), Op::Multiply(7));
        assert_eq!(Op::from_str("/7"), Op::Divide(7));
        assert_eq!(Op::from_str("1->9"), Op::Replace(1, 9));
        assert_eq!(Op::from_str("oct"), Op::Octal);
        assert_eq!(Op::from_str("bksp"), Op::Backspace);
    }

    // Verify append operation does what it should
    #[test]
    fn test_append() {
        // Try each operation from zero
        assert_eq!(Op::from_str("7").eval(0), 7);
        assert_eq!(Op::from_str("7").eval(1), 17);
        assert_eq!(Op::from_str("7").eval(11), 117);
    }

    // Verify multiply operation does what it should
    #[test]
    fn test_multiply() {
        // Try each operation from zero
        assert_eq!(Op::from_str("*7").eval(0), 0);
        assert_eq!(Op::from_str("*7").eval(9), 63);
        assert_eq!(Op::from_str("*7").eval(11), 77);
    }

    // Verify divide operation does what it should
    #[test]
    fn test_divide() {
        // Try each operation from zero
        assert_eq!(Op::from_str("/7").eval(0), 0);
        assert_eq!(Op::from_str("/7").eval(6), 0);
        assert_eq!(Op::from_str("/7").eval(7), 1);
        assert_eq!(Op::from_str("/7").eval(8), 1);
        assert_eq!(Op::from_str("/7").eval(776), 110);
        assert_eq!(Op::from_str("/7").eval(777), 111);
    }

    // Verify replace operation does what it should
    #[test]
    fn test_replace() {
        // Try each operation from zero
        assert_eq!(Op::from_str("1->2").eval(0), 0);
        assert_eq!(Op::from_str("1->2").eval(1), 2);
        assert_eq!(Op::from_str("1->2").eval(2), 2);
        assert_eq!(Op::from_str("1->2").eval(3), 3);
        assert_eq!(Op::from_str("1->2").eval(15), 25);
        assert_eq!(Op::from_str("1->2").eval(51), 52);
        assert_eq!(Op::from_str("3->0").eval(3), 0);
        assert_eq!(Op::from_str("0->3").eval(0), 3);    // Tricky!
        assert_eq!(Op::from_str("0->3").eval(20), 23);
        assert_eq!(Op::from_str("0->3").eval(45), 45);
    }

    // Verify octal operation does what it should
    #[test]
    fn test_octal() {
        let op = Op::from_str("oct");
        
        assert_eq!(op.eval(0), 0);
        assert_eq!(op.eval(1), 1);
        assert_eq!(op.eval(7), 7);
        assert_eq!(op.eval(8), 10);
        assert_eq!(op.eval(9), 11);
        assert_eq!(op.eval(10), 12);
        assert_eq!(op.eval(88), 130);
    }

    // Verify backspace operation does what it should
    #[test]
    fn test_backspace() {
        let op = Op::from_str("bksp");
        
        assert_eq!(op.eval(0), 0);
        assert_eq!(op.eval(1), 0);
        assert_eq!(op.eval(9), 0);
        assert_eq!(op.eval(10), 1);
        assert_eq!(op.eval(19), 1);
        assert_eq!(op.eval(12345), 1234);
    }

    // Test computing reachable set and summing the result
    #[test]
    fn test_sum_reachable() {
        let input = Input::read(EXAMPLE1);

        assert_eq!(Day5::sum_reachable(&input, Some(3)), 4268);  // part 1 example
        assert_eq!(Day5::sum_reachable(&input, None), 35332647); // part 2 example
    }

    #[test]
    // Compute part 1 result on example 1 and confirm expected value.
    fn test_part1() {
        // Based on the example in part 1.
        let d: Day5 = Day5::new();
        assert_eq!(d.part1(EXAMPLE1), Answer::Numeric(4268));
    }


    #[test]
    // Compute part 2 result on example 2 and confirm expected value.
    fn test_part2() {
        // Based on the example in part 2.
        let d: Day5 = Day5::new();
        assert_eq!(d.part2(EXAMPLE1), Answer::Numeric(35332647));
    }
    
}
