
use std::collections::HashSet;

enum Operation {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Operation {
    fn apply(&self, value: u64) -> u64 {
        match self {
            Operation::Append(digit) => {
              value * 10 + digit
            }
            Operation::Multiply(factor) => value * factor,
            Operation::Divide(divisor) => value / divisor,
            Operation::Replace(from, to) => {
                let value_str = value.to_string();
                let replaced = value_str.replace(&from.to_string(), &to.to_string());
                replaced.parse::<u64>().unwrap_or(value)
            }
            Operation::Octal => {
                let octal_str = format!("{:o}", value);
                octal_str.parse::<u64>().unwrap_or(value)
            }
            Operation::Backspace => {
              if value < 10 { value } else { value / 10 }
            }
        }
    }
}

pub fn solve(input: &str) {
  let commands = input.split_whitespace().map(|cmd| {
    let inner = &cmd[1..cmd.len()-1];
    if inner == "oct" {
        Operation::Octal
    } else if inner == "bksp" {
        Operation::Backspace
    } else if inner.starts_with('*') {
        let factor = inner[1..].parse::<u64>().unwrap();
        Operation::Multiply(factor)
    } else if inner.starts_with('/') {
        let divisor = inner[1..].parse::<u64>().unwrap();
        Operation::Divide(divisor)
    } else if inner.contains("->") {
      if let Some((from_str, to_str)) = inner.split_once("->") {
        let from = from_str.parse::<u64>().unwrap();
        let to = to_str.parse::<u64>().unwrap();
        Operation::Replace(from, to)
      } else {
        panic!("Invalid replace operation: {}", inner);
      }
    } else {
        let digit = inner.parse::<u64>().unwrap();
        Operation::Append(digit)
    }
  }).collect::<Vec<Operation>>();

  part1(&commands);
  part2(&commands);

}


fn part1(commands: &[Operation]) {
  let mut results = HashSet::new();
  backtrack1(commands, 3, &mut results, 0);
  println!("{:?}", results.iter().sum::<u64>());
}

fn part2(commands: &[Operation]) {
  let mut results = HashSet::new();
  backtrack2(commands, &mut results, 0);
  println!("{:?}", results.iter().sum::<u64>());
}

fn backtrack1(commands: &[Operation], steps: u8, results: &mut HashSet<u64>, value: u64) {
  results.insert(value);
  if steps == 0 {
      return;
  }
  for i in 0..commands.len() {
    backtrack1(commands, steps - 1, results, commands[i].apply(value));
  }
}

fn backtrack2(commands: &[Operation], results: &mut HashSet<u64>, value: u64) {
  results.insert(value);

  for i in 0..commands.len() {
    let new_value = commands[i].apply(value);
    if results.contains(&new_value) || new_value / 10000 > 0 {
        continue;
    }
    backtrack2(commands, results, new_value);
  }
}
