use itertools::Itertools;
use rust_util::{
    Day,
    grid::Grid,
    search::{Boundry, Cost, dijkstra},
};
use std::{error::Error, fmt::Display};

#[derive(Eq, PartialEq)]
enum Tile {
    Shelter,
    Robot,
    Path,
    Crystal,
}
impl Cost for Tile {
    fn cost(&self) -> usize {
        1
    }
}
impl Boundry for Tile {
    fn is_bound(&self) -> bool {
        *self == Tile::Crystal
    }
}
impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Tile::Crystal,
            '.' => Tile::Path,
            '@' => Tile::Robot,
            'S' => Tile::Shelter,
            x => unreachable!("Unknown char: {x}"),
        }
    }
}
impl Display for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Tile::Shelter => 'S',
                Tile::Robot => '@',
                Tile::Path => '.',
                Tile::Crystal => '#',
            }
        )
    }
}

pub struct Solve {
    // Vec of Lanes (inner vec is 1 region).
    regions: Vec<Vec<Grid<Tile>>>,
}

impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Solve {
            regions: value
                .split("\n\n")
                .map(|raw_reg| parse_region(raw_reg))
                .collect(),
        })
    }
}

fn parse_region(inp: &str) -> Vec<Grid<Tile>> {
    // Lanes start left of each '@'
    // Strip first and last lines, those are boundaries anyways
    // - Find each @
    // - Slice each line between prior '@' and next
    // - join those slices with newlines
    // - _then_ parse tiles, skipping crystals. Need 0,0 to be the '@'

    // Find all the '@' to get the origin of each lane; making sure
    // we add one more for the last lane
    let mut lines = inp.lines();
    let width = lines.next().unwrap().len();
    let mut origins: Vec<usize> = lines
        .next()
        .unwrap()
        .char_indices()
        .filter(|(_, c)| *c == '@')
        .map(|(idx, _)| idx)
        .collect();
    origins.push(width);

    // Burn first/last line that's also a boundary, but now we'll slice into
    // each lane to construct subgrids
    let mut scan: Vec<&str> = inp.lines().collect();
    scan.remove(0);
    scan.pop();
    origins
        .windows(2)
        // Subtract 1 to remove borders or the origins
        // Left is inclusive, right is exclusive
        .map(|win| (win[0], win[1] - 1))
        .map(|(left, right)| {
            scan.iter()
                .map(|line| line[left..right].to_string())
                .join("\n")
        })
        .map(Grid::<Tile>::new_from)
        .collect()
}

impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        // Something interesting: The input has all the robots in their own sub-graphs/'lanes' which don't
        // have any path connections. There's also only one shelter per lane, so it's only a matter of
        // finding the shortest path for each robot independently (could parallelize if you wanted to).
        //
        // You already have a search helper for grids. The input happens to put the robot in top left and
        // goals in bottom right so it works OOTB if you parse each lane into it's own grid (skipping
        // crystals entirely).

        let ans: usize = self
            .regions
            .iter()
            .map(|region| region.iter().map(|lane| dijkstra(lane)).sum::<usize>())
            .product();
        Ok(Box::new(ans))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        Ok(Box::new(1))
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    const R1: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";
    const R2: &str = "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";
    const R3: &str = "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test_case(R1, 28)]
    #[test_case(R2, 36)]
    #[test_case(R3, 48)]
    #[test_case([R1,R2,R3].join("\n\n").as_str() , 48384)]
    fn p1(inp: &str, exp: usize) {
        let solve = Solve::try_from(inp.to_string()).unwrap();
        assert_eq!(
            format!("{}", solve.p1().unwrap()).parse::<usize>().unwrap(),
            exp
        );
    }
}
