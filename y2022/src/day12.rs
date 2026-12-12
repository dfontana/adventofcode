use rust_util::{
  Day,
  grid::{Dir, Grid},
  search::dijkstra_from,
};
use std::{error::Error, fmt::Display};

type Pos = (usize, usize);

pub struct Solve {
  heights: Grid<u8>,
  start: Pos,
  end: Pos,
}

impl TryFrom<String> for Solve {
  type Error = Box<dyn Error>;

  fn try_from(value: String) -> Result<Self, Self::Error> {
    let mut heights = Grid::new_from_map(value, |c| c as u8);
    let find = |marker| {
      heights
        .iter()
        .find_map(|(y, x, &c)| (c == marker).then_some((y, x)))
    };
    let start = find(b'S').ok_or("Start not found")?;
    let end = find(b'E').ok_or("Goal not found")?;
    heights.put(start.0, start.1, b'a');
    heights.put(end.0, end.1, b'z');
    Ok(Solve {
      heights,
      start,
      end,
    })
  }
}

impl Solve {
  // Walk downhill from E in both parts, reversing the one-step climb rule.
  fn search(&self, is_goal: impl Fn(Pos) -> bool) -> usize {
    dijkstra_from(self.end, is_goal, |(y, x)| {
      let height = *self.heights.at(y, x).unwrap();
      [Dir::N, Dir::S, Dir::W, Dir::E]
        .into_iter()
        .filter_map(move |dir| {
          let (pos, &next) = self.heights.at_step(y, x, 1, &dir)?;
          (next + 1 >= height).then_some((pos, 1))
        })
    })
    .unwrap_or(0)
  }
}

impl Day for Solve {
  fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
    Ok(Box::new(self.search(|pos| pos == self.start)))
  }

  fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
    Ok(Box::new(
      self.search(|(y, x)| self.heights.at(y, x) == Some(&b'a')),
    ))
  }
}

#[test]
fn example() {
  let input = "Sabqponm
abcryxxl
accszExk
acctuvwj
abdefghi";
  let solve = Solve::try_from(input.to_owned()).unwrap();
  assert_eq!(solve.p1().unwrap().to_string(), "31");
  assert_eq!(solve.p2().unwrap().to_string(), "29");
}
