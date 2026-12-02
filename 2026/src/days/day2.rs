use std::collections::HashMap;
use std::iter;

const PATTERN: &str = "roygbv";

type StepMap = HashMap<char, HashMap<char, i32>>;
type CountArray = [(char, u16); PATTERN.len()];

pub fn solve(input: &str) {
  let map = precalculate_map();

  solve1(input, &map);
  solve2(input, &map);
}

fn solve1(input: &str, map: &StepMap) {
  let pairs= iter::once('r')
    .chain(input.chars())
    .zip(input.chars());

  let sum = pairs
    .map(|(a, b)| map.get(&a).unwrap().get(&b).unwrap())
    .sum::<i32>();

  println!("Part 1: {}", sum);
}

fn solve2(input: &str, map: &StepMap) {
  let mut counts: CountArray = input.chars().fold(PATTERN.chars().map(|c| (c, 0)).collect::<Vec<_>>().try_into().unwrap(), |mut acc, c| {
    let pos = PATTERN.find(c).unwrap();
    acc[pos].1 += 1;
    acc
  });

  let mut total = 0;
  let mut current = 'r';
  for _ in 0..input.len() {
    let mut best_candidate = None;
    let mut best_distance = -1;
    for (c, count) in counts.iter().copied() {
      if count > 0 {
        let distance = *map.get(&current).unwrap().get(&c).unwrap();
        if distance > best_distance {
          best_distance = distance;
          best_candidate = Some(c);
        }
      }
    }

    if let Some(candidate) = best_candidate {
      let pos = PATTERN.find(candidate).unwrap();
      counts[pos].1 -= 1;
      total += best_distance;
      current = candidate;
    }
  }

  println!("Part 2: {}", total);
}

fn precalculate_map() -> StepMap {
  let mut steps: StepMap = HashMap::new();

  for (i, a) in PATTERN.chars().enumerate() {
    for (j, b) in PATTERN.chars().enumerate() {
      if i == j {
        steps.entry(a)
             .or_insert_with(HashMap::new)
             .entry(b)
             .or_insert(6);
      } else {
        let diff =  if j > i  { j-i } else { PATTERN.len() - i+j };
        steps.entry(a)
             .or_insert_with(HashMap::new)
             .entry(b)
             .or_insert(diff.try_into().unwrap());
      }
    }
  }

  steps
}
