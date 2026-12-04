pub fn solve(input: &str) {
  part1(input);
  part2(input);
}

fn part1(input: &str) {
  let sum: usize = input.lines().map(instructions).sum();

  println!("Part1: {}", sum);
}

fn part2(input: &str) {
  let joined_line = input.lines().collect::<String>();

  println!("Part2: {}", instructions(&joined_line));
}

fn instructions(line: &str) -> usize {
  for size in 1..line.len() {
    let bytes = line.as_bytes();
    if is_eligible(bytes, size) {
      return size;
    }
  }

  return line.len();
}

fn is_eligible(line: &[u8], batch: usize) -> bool {
  for i in 0..batch {
    let mut prev = '?';
    for start in 0..line.len()/batch+1 {
      let char = *line.get(start * batch + i).unwrap_or(&b'?') as char;

      if char == '?' {
        continue
      }
      if prev == '?' {
        prev = char;
        continue;
      }
      if prev != char {
        return false
      }
    }
  }
  return true;
}
