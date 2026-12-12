use rust_util::{Day, grid::Grid, search::dijkstra};
use std::{error::Error, fmt::Display};

pub struct Solve {
  grid: Grid<usize>,
}

impl TryFrom<String> for Solve {
  type Error = Box<dyn Error>;

  fn try_from(input: String) -> Result<Self, Self::Error> {
    Ok(Solve {
      grid: Grid::new_from_map(input, |c| c.to_digit(10).unwrap() as usize),
    })
  }
}

impl Day for Solve {
  fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
    Ok(Box::new(dijkstra(&self.grid)))
  }

  fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
    let (h, w) = (self.grid.height(), self.grid.width());
    let mut expanded = Grid::new(vec![vec![0; w * 5]; h * 5]);
    for (y, x, &risk) in self.grid.iter() {
      for dy in 0..5 {
        for dx in 0..5 {
          let next = (risk + dy + dx - 1) % 9 + 1;
          expanded.put(y + dy * h, x + dx * w, next);
        }
      }
    }
    Ok(Box::new(dijkstra(&expanded)))
  }
}

#[test]
fn example() {
  let input = "1163751742
1381373672
2136511328
3694931569
7463417111
1319128137
1359912421
3125421639
1293138521
2311944581";
  let solve = Solve::try_from(input.to_owned()).unwrap();
  assert_eq!(solve.p1().unwrap().to_string(), "40");
  assert_eq!(solve.p2().unwrap().to_string(), "315");
}
