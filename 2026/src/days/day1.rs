use std::collections::HashMap;

pub fn solve(input: &str) {
  let mut count: HashMap<i32, i32> = HashMap::new();

  for num in input
  .lines()
  .map(|line| line.parse::<i32>().unwrap()) {
    *count.entry(num).or_insert(0) += 1;
  }

  // sorted by frequency
  let mut sorted: Vec<(i32, i32)> = count.into_iter().collect();
  sorted.sort_by(|a, b| b.1.cmp(&a.1));

  let top_three: i32 = sorted.iter()
    .take(3)
    .map(|(num, _)| *num)
    .product();

  let least_three: i32 = sorted.iter()
    .rev()
    .take(3)
    .map(|(num, _)| *num)
    .product();

  println!("Part 1: {}", top_three);
  println!("Part 2: {}", least_three);
}
