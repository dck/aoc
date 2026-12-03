pub fn solve(input: &str) {
  let grid: Vec<Vec<char>> = input
    .lines()
    .map(|line| line.chars().collect()).collect();

  part1(&grid);
  part2(&grid);
}


fn part1(grid: &Vec<Vec<char>>) {
  let mut count = 0;
  for i in 0..grid.len()-1 {
    for j in 0..grid[i].len()-1 {
      for c in 1..grid[i].len()-j {
        if i + c >= grid.len() || j + c >= grid[i].len() {
          break;
        }
        if grid[i][j] == '#' && grid[i][j+c] == '#' && grid[i+c][j] == '#' && grid[i+c][j+c] == '#' {
          count += 1;
        }
      }
    }
  }
  println!("Part 1: {}", count);
}

fn part2(grid: &[Vec<char>]) {
  let is_tree = |row: usize, col: Option<usize>| -> bool {
    col.and_then(|c| grid.get(row).and_then(|r| r.get(c))) == Some(&'#')
  };

  let mut count = 0;

  for (i, row) in grid.iter().enumerate() {
    for (j, &ch) in row.iter().enumerate() {
      if ch != '#' {
        continue;
      }

      for di in 1..grid.len() - i {
        for dj in 0..row.len() - j {
          if is_tree(i + di, Some(j + dj))
            && is_tree(i + dj, j.checked_sub(di))
            && is_tree(i + di + dj, (j + dj).checked_sub(di))
          {
            count += 1;
          }
        }
      }
    }
  }

  println!("Part 2: {}", count);
}
