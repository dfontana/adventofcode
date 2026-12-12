use rust_util::{
  Day,
  grid::{Dir, Grid},
  search::{Boundry, Cost, dijkstra_with},
};
use std::{error::Error, fmt::Display};

pub struct Solve {
  grid: Grid<usize>,
}

impl TryFrom<String> for Solve {
  type Error = Box<dyn Error>;

  fn try_from(value: String) -> Result<Self, Self::Error> {
    Ok(Solve {
      grid: Grid::new_from_map(value, |c| c.to_digit(10).unwrap() as usize),
    })
  }
}

impl Solve {
  fn search(&self, minstep: usize, maxstep: usize) -> usize {
    dijkstra_with(&self.grid, Dir::Idle, |grid, y, x, d| {
      let mut neighbors = Vec::new();

      // Each edge covers a full straight run, so the next run must turn.
      for dir in [Dir::N, Dir::S, Dir::W, Dir::E] {
        if dir == d || dir == d.rev() {
          continue;
        }

        let mut cost = 0;
        for dist in 1..=maxstep {
          let Some(((rr, cc), tile)) = grid.at_step(y, x, dist, &dir) else {
            break;
          };
          if tile.is_bound() {
            break;
          }
          cost += tile.cost();
          if dist >= minstep {
            neighbors.push(((rr, cc, dir), cost));
          }
        }
      }
      neighbors
    })
  }
}

impl Day for Solve {
  fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
    Ok(Box::new(self.search(1, 3)))
  }

  fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
    Ok(Box::new(self.search(4, 10)))
  }
}

#[test]
fn example() {
  let input = "2413432311323
3215453535623
3255245654254
3446585845452
4546657867536
1438598798454
4457876987766
3637877979653
4654967986887
4564679986453
1224686865563
2546548887735
4322674655533";
  let solve = Solve::try_from(input.to_owned()).unwrap();
  assert_eq!(solve.p1().unwrap().to_string(), "102");
  assert_eq!(solve.p2().unwrap().to_string(), "94");
}
