use rust_util::{
    Day,
    grid::Grid,
    search::{Boundry, Cost, try_dijkstra},
};
use std::{error::Error, fmt::Display};

type Loc = (usize, usize);
const SIZE: usize = 71;
const FALLING: usize = 1024;

#[derive(Clone)]
enum Tile {
    Open,
    Wall,
}

impl Boundry for Tile {
    fn is_bound(&self) -> bool {
        matches!(self, Tile::Wall)
    }
}

impl Cost for Tile {
    fn cost(&self) -> usize {
        1
    }
}

pub struct Solve {
    bytes: Vec<Loc>,
}

impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Solve {
            bytes: value
                .lines()
                .filter_map(|l| l.split_once(','))
                .map(|(x, y)| (y.parse().unwrap(), x.parse().unwrap()))
                .collect(),
        })
    }
}

fn memory(bytes: &[Loc], size: usize) -> Grid<Tile> {
    let mut grid = Grid::new(vec![vec![Tile::Open; size]; size]);
    for &(y, x) in bytes {
        grid.put(y, x, Tile::Wall);
    }
    grid
}

// Adding walls can only remove paths. Search for the first blocking byte
// without running a full shortest-path search after every single drop.
fn first_blocker(bytes: &[Loc], size: usize) -> Option<Loc> {
    let (mut lo, mut hi) = (0, bytes.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if try_dijkstra(&memory(&bytes[..=mid], size)).is_some() {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    bytes.get(lo).copied()
}

impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        let grid = memory(&self.bytes[..FALLING.min(self.bytes.len())], SIZE);
        Ok(Box::new(try_dijkstra(&grid).ok_or("No path")?))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        match first_blocker(&self.bytes, SIZE) {
            Some((y, x)) => Ok(Box::new(format!("{x},{y}"))),
            None => Ok(Box::new(0)),
        }
    }
}

#[test]
fn example() {
    let input = "5,4
4,2
4,5
3,0
2,1
6,3
2,4
1,5
0,6
3,3
2,6
5,1
1,2
5,5
2,5
6,5
1,4
0,4
6,4
1,1
6,1
1,0
0,5
1,6
2,0";
    let solve = Solve::try_from(input.to_owned()).unwrap();
    assert_eq!(try_dijkstra(&memory(&solve.bytes[..12], 7)), Some(22));
    assert_eq!(first_blocker(&solve.bytes[..12], 7), None);
    assert_eq!(first_blocker(&solve.bytes, 7), Some((1, 6)));
    assert_eq!(first_blocker(&[(0, 0)], 7), Some((0, 0)));
}
