use std::collections::{HashMap, VecDeque};

pub fn solve(input: &str) {
  let mut matrix: HashMap<usize, Vec<usize>> = HashMap::new();
  for line in input.lines() {
    let Some((id, neighbors)) = line.split_once('-') else {
        continue;
    };
    let key = id.parse::<usize>().unwrap();
    let values = neighbors.split(',').map(|v| v.parse::<usize>().unwrap()).collect::<Vec<usize>>();
    for neighbor in values {
        matrix.entry(neighbor).or_default().push(key);
        matrix.entry(key).or_default().push(neighbor);
    }
  }

  println!("Part 1: {}", part1(&matrix));
  println!("Part 2: {:?}", part2(&matrix));
}

fn part1(matrix: &HashMap<usize, Vec<usize>>) -> usize {
  let mut distances: HashMap<usize, usize> = HashMap::new();
  for (&id, neighbors) in matrix {
    if neighbors.len() == 2 {
      distances.insert(id, 0);
      bfs(matrix, &mut distances, id);
    }
  }

  *distances.iter().max_by_key(|(_, v)| *v ).unwrap().0
}


fn part2(matrix: &HashMap<usize, Vec<usize>>) -> (isize, isize) {
    let corners = matrix
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(&id, _)| id)
        .collect::<Vec<usize>>();

    let origin = corners[0];
    let corner_distances: Vec<(usize, usize)> = corners
        .iter()
        .filter(|&&id| id != origin)
        .map(|&id| (id, distance_to(matrix, origin, id)))
        .collect();
    let &(opposite, diagonal) = corner_distances
        .iter()
        .max_by_key(|(_, distance)| distance)
        .unwrap();

    let side = diagonal / 2;

    let adjacent: Vec<usize> = corner_distances
        .iter()
        .filter(|(_, distance)| *distance == side)
        .map(|&(id, _)| id)
        .collect();

    let ordered_corners = [
        origin,
        adjacent[0],
        adjacent[1],
        opposite,
    ];

    let mut distances: HashMap<usize, Vec<usize>> = HashMap::new();
    for &id in &[1, 2, 3, 2026] {
        let dists = ordered_corners
            .iter()
            .map(|&corner| distance_to(matrix, corner, id))
            .collect();

        distances.insert(id, dists);
    }

    let mut local_coordinates = HashMap::new();
    for &id in &[1, 2, 3, 2026] {
        local_coordinates.insert(
            id,
            coordinates(&distances[&id], side).unwrap()
        );
    }
    let (transform, offset) = find_transform(&local_coordinates).unwrap();
    let (x, y) = local_coordinates[&2026];
    let (tx, ty) = transform(x as isize, y as isize);

    (
        tx + offset.0,
        ty + offset.1,
    )
}


fn find_transform(
    local: &HashMap<usize, (usize, usize)>,
) -> Option<(fn(isize, isize) -> (isize, isize), (isize, isize))> {
    let given = HashMap::from([
        (1, (47, 30)),
        (2, (29, 59)),
        (3, (56, 35)),
    ]);

    let transforms: [fn(isize, isize) -> (isize, isize); 8] = [
        |x, y| (x, y),
        |x, y| (x, -y),
        |x, y| (-x, y),
        |x, y| (-x, -y),
        |x, y| (y, x),
        |x, y| (y, -x),
        |x, y| (-y, x),
        |x, y| (-y, -x),
    ];

    for transform in transforms {
        let (x1, y1) = local[&1];
        let (tx1, ty1) = transform(x1 as isize, y1 as isize);
        let offset = (
            47 - tx1,
            30 - ty1,
        );
        let matches = [2, 3].iter().all(|&id| {
            let (x, y) = local[&id];
            let (tx, ty) = transform(x as isize, y as isize);

            let target = given[&id];

            (tx + offset.0, ty + offset.1) == target
        });

        if matches {
            return Some((transform, offset));
        }
    }

    None
}

fn coordinates(distances: &[usize], side: usize) -> Option<(usize, usize)> {
    let [da, db, dc, dd] = distances else {
        return None;
    };

    let x = (side + da - db) / 2;
    let y = (side + da - dc) / 2;

    if (side - x) + (side - y) != *dd {
        return None;
    }

    Some((x, y))
}

fn bfs(matrix: &HashMap<usize, Vec<usize>>, distances: &mut HashMap<usize, usize>, start: usize) {
  let mut frontier = VecDeque::new();
  frontier.push_back(start);

  while let Some(current) = frontier.pop_front() {
    if let Some(neighbors) = matrix.get(&current) {
      for &neighbor in neighbors {
        let current_distance = *distances.get(&current).unwrap();
        let neighbor_distance = *distances.get(&neighbor).unwrap_or(&usize::MAX);
        if current_distance + 1 < neighbor_distance {
          distances.insert(neighbor, current_distance + 1);
          frontier.push_back(neighbor);
        }
      }
    }
  }
}

fn distance_to(matrix: &HashMap<usize, Vec<usize>>, start: usize, end: usize) -> usize {
  let mut distances: HashMap<usize, usize> = HashMap::new();
  distances.insert(start, 0);
  bfs(matrix, &mut distances, start);
  *distances.get(&end).unwrap_or(&usize::MAX)
}
