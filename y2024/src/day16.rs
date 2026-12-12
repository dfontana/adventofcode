use rust_util::{
    Day,
    grid::{Dir, Grid},
    search::dijkstra_from,
};
use std::{error::Error, fmt::Display};

type Loc = (usize, usize);
pub struct Solve {
    grid: Grid<char>,
    start: Loc,
    end: Loc,
}
impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let grid = Grid::new_from(value);
        let start_pos = grid
            .iter()
            .find_map(|(y, x, c)| match c {
                'S' => Some((y, x)),
                _ => None,
            })
            .unwrap();
        let end_pos = grid
            .iter()
            .find_map(|(y, x, c)| match c {
                'E' => Some((y, x)),
                _ => None,
            })
            .unwrap();
        Ok(Solve {
            grid,
            start: (start_pos.0, start_pos.1),
            end: (end_pos.0, end_pos.1),
        })
    }
}
impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        let cost = dijkstra_from(
            (self.start, Dir::E),
            |(pos, _)| pos == self.end,
            |((y, x), facing)| {
                [Dir::N, Dir::S, Dir::W, Dir::E]
                    .into_iter()
                    .filter_map(move |dir| {
                        if dir == facing.rev() {
                            return None;
                        }
                        let (pos, tile) = self.grid.at_step(y, x, 1, &dir)?;
                        let cost = if dir == facing { 1 } else { 1001 };
                        (*tile != '#').then_some(((pos, dir), cost))
                    })
            },
        )
        .ok_or("Did not find path to target")?;
        Ok(Box::new(cost))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        Ok(Box::new(1))
    }
}

#[test]
fn example() {
    let input = "###############
#.......#....E#
#.#.###.#.###.#
#.....#.#...#.#
#.###.#####.#.#
#.#.#.......#.#
#.#.#####.###.#
#...........#.#
###.#.#####.#.#
#...#.....#.#.#
#.#.#.###.#.#.#
#.....#...#.#.#
#.###.#.#.#.#.#
#S..#.....#...#
###############";
    let solve = Solve::try_from(input.to_owned()).unwrap();
    assert_eq!(solve.p1().unwrap().to_string(), "7036");
}
