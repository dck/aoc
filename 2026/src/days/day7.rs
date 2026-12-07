use std::collections::HashMap;

#[derive(Clone, Copy)]
enum Operation<'a> {
    At {
        x: i32,
        y: i32,
    },
    From {
        dx: i32,
        dy: i32,
        reference: &'a str,
    },
    Between {
        first: &'a str,
        second: &'a str,
    },
}

struct Location<'a> {
    instructions: HashMap<&'a str, Vec<Operation<'a>>>,
    cache: HashMap<&'a str, (i64, i64)>,
}

impl<'a> Location<'a> {
    fn new() -> Self {
        Self {
            instructions: HashMap::new(),
            cache: HashMap::new(),
        }
    }

    fn add_instruction(&mut self, name: &'a str, op: Operation<'a>) {
        self.instructions.entry(name).or_default().push(op);
    }

    fn calculate(&mut self, name: &'a str) -> Option<(i64, i64)> {
        if let Some(&coords) = self.cache.get(name) {
            return Some(coords);
        }

        let mut instructions = self.instructions.get(name)?.clone();
        instructions.sort_unstable_by(|a, b| {
            match (a, b) {
                (Operation::At { .. }, Operation::At { .. }) => std::cmp::Ordering::Equal,
                (Operation::At { .. }, _) => std::cmp::Ordering::Less,
                (_, Operation::At { .. }) => std::cmp::Ordering::Greater,
                _ => std::cmp::Ordering::Equal,
            }
        });

        let result: Option<(i64, i64)> = instructions.iter().find_map(|op| {
            match op {
                Operation::At { x, y } => Some((*x as i64, *y as i64)),
                Operation::From { dx, dy, reference } => {
                    if let Some((rx, ry)) = self.calculate(reference) {
                        Some((rx + (*dx as i64), ry + (*dy as i64)))
                    } else {
                        None
                    }
                }
                Operation::Between { first, second } => {
                    match (
                        self.calculate(first),
                        self.calculate(second),
                    ) {
                        (Some((fx, fy)), Some((sx, sy))) => {
                            Some(((fx + sx) / 2, (fy + sy) / 2))
                        }
                        _ => None,
                    }
                }
            }
        });

        if let Some(coords) = result {
            self.cache.insert(name, coords);
        }
        result
    }

    fn solve_with_guesses(&mut self, target: &'a str) -> Option<(i64, i64)> {
        self.cache.clear();

        for (&name, instructions) in &self.instructions {
            for op in instructions {
                if let Operation::At { x, y } = op {
                    self.cache.insert(name, (*x as i64, *y as i64));
                    break;
                }
            }
        }

        loop {
            let mut updates: HashMap<&'a str, (i64, i64)> = HashMap::new();

            for (&name, instructions) in &self.instructions {
                let name_coords = self.cache.get(name).copied();

                for op in instructions {
                    match op {
                        Operation::From { dx, dy, reference } => {
                            let reference_coords = self.cache.get(reference).copied();

                            match (name_coords, reference_coords) {
                                (None, Some((rx, ry))) => {
                                    updates.insert(
                                        name,
                                        (rx + *dx as i64, ry + *dy as i64),
                                    );
                                }
                                (Some((nx, ny)), None) => {
                                    updates.insert(
                                        *reference,
                                        (nx - *dx as i64, ny - *dy as i64),
                                    );
                                }
                                _ => {}
                            }
                        }

                        Operation::Between { first, second } => {
                            let first_coords = self.cache.get(first).copied();
                            let second_coords = self.cache.get(second).copied();

                            match (name_coords, first_coords, second_coords) {
                                (None, Some((fx, fy)), Some((sx, sy))) => {
                                    updates.insert(
                                        name,
                                        ((fx + sx) / 2, (fy + sy) / 2),
                                    );
                                }

                                (Some((mx, my)), Some((fx, fy)), None) => {
                                    updates.insert(
                                        *second,
                                        (2 * mx - fx, 2 * my - fy),
                                    );
                                }

                                (Some((mx, my)), None, Some((sx, sy))) => {
                                    updates.insert(
                                        *first,
                                        (2 * mx - sx, 2 * my - sy),
                                    );
                                }

                                _ => {}
                            }
                        }

                        Operation::At { .. } => {}
                    }
                }
            }

            let mut changed = false;

            for (name, coords) in updates {
                if !self.cache.contains_key(name) {
                    self.cache.insert(name, coords);
                    changed = true;
                }
            }

            if !changed {
                break;
            }

            if let Some(&coords) = self.cache.get(target) {
                return Some(coords);
            }
        }

        self.cache.get(target).copied()
    }
}

pub fn solve(input: &str) {
    let mut location = Location::new();

    input.lines().for_each(|line| {
        let (name, rest) = line.split_once(" is ").unwrap();
        if rest.starts_with("at ") {
            let coords = &rest[3..];
            let (x, y) = coords.split_once(',').unwrap();
            location.add_instruction(name, Operation::At {
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
            });
        } else if rest.starts_with('+') || rest.starts_with('-') {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let (dx, dy) = parts[0].split_once(',').unwrap();
            let reference = parts[2];
            location.add_instruction(name, Operation::From {
                dx: dx.parse().unwrap(),
                dy: dy.parse().unwrap(),
                reference,
            });
        } else if rest.starts_with("between ") {
            let parts: Vec<&str> = rest[8..].split(" and ").collect();
            let first = parts[0];
            let second = parts[1];
            location.add_instruction(name, Operation::Between { first, second });
        }
    });

    println!("Part 1: {:?}", location.calculate("SHOVEL").unwrap());
    println!("Part 2: {:?}", location.solve_with_guesses("X"));
}
