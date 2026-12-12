use rust_util::{
    Day,
    grid::{Dir, Grid},
};
use std::{error::Error, fmt::Display};

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Trace {
    Obstructed,
    Damaged,
    V,
    H,
    TL,
    TR,
    BL,
    BR,
}
impl Trace {
    fn values() -> Vec<Trace> {
        vec![
            Trace::V,
            Trace::H,
            Trace::TL,
            Trace::TR,
            Trace::BL,
            Trace::BR,
        ]
    }
}
impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Trace::Obstructed => '#',
                Trace::Damaged => '.',
                Trace::V => '|',
                Trace::H => '-',
                Trace::TL => 'F',
                Trace::TR => '7',
                Trace::BL => 'L',
                Trace::BR => 'J',
            }
        )
    }
}
impl From<char> for Trace {
    fn from(c: char) -> Self {
        match c {
            '#' => Trace::Obstructed,
            '.' => Trace::Damaged,
            '|' => Trace::V,
            '-' => Trace::H,
            'F' => Trace::TL,
            '7' => Trace::TR,
            'L' => Trace::BL,
            'J' => Trace::BR,
            _ => unreachable!("Unknown char: {c}"),
        }
    }
}
pub struct Solve {
    grid: Grid<Trace>,
}
impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Solve {
            grid: Grid::new_from(value),
        })
    }
}
fn matches(grid: &Grid<Trace>, y: usize, x: usize, with_dmg: bool) -> Option<Trace> {
    let above = grid.at_step(y, x, 1, &Dir::N).map(|(_, s)| s);
    let below = grid.at_step(y, x, 1, &Dir::S).map(|(_, s)| s);
    let left = grid.at_step(y, x, 1, &Dir::W).map(|(_, s)| s);
    let right = grid.at_step(y, x, 1, &Dir::E).map(|(_, s)| s);

    let mut tot = 0;
    let mut dirs = (false, false, false, false);
    if above.is_some_and(|s| {
        *s == Trace::TL || *s == Trace::TR || *s == Trace::V || (with_dmg && *s == Trace::Damaged)
    }) {
        tot += 1;
        dirs.0 = true;
    }
    if below.is_some_and(|s| {
        *s == Trace::BL || *s == Trace::BR || *s == Trace::V || (with_dmg && *s == Trace::Damaged)
    }) {
        tot += 1;
        dirs.2 = true;
    }
    if left.is_some_and(|s| {
        *s == Trace::BL || *s == Trace::TL || *s == Trace::H || (with_dmg && *s == Trace::Damaged)
    }) {
        tot += 1;
        dirs.3 = true;
    }
    if right.is_some_and(|s| {
        *s == Trace::BR || *s == Trace::TR || *s == Trace::H || (with_dmg && *s == Trace::Damaged)
    }) {
        tot += 1;
        dirs.1 = true;
    }
    if tot != 2 {
        return None;
    }
    match dirs {
        // t, r, b, l
        (_, true, _, true) => Some(Trace::H),
        (true, _, true, _) => Some(Trace::V),
        (true, true, _, _) => Some(Trace::BL),
        (_, true, true, _) => Some(Trace::TL),
        (_, _, true, true) => Some(Trace::TR),
        (true, _, _, true) => Some(Trace::BR),
        _ => None,
    }
}
impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        let mut solved = self.grid.clone();
        loop {
            let mut touched = false;
            for (y, x, _) in self.grid.iter() {
                let t = solved.at(y, x).unwrap();
                if *t != Trace::Damaged {
                    continue;
                }
                if let Some(p) = matches(&solved, y, x, false) {
                    solved.put(y, x, p);
                    touched = true;
                } else if let Some(p) = matches(&solved, y, x, true) {
                    solved.put(y, x, p);
                    touched = true;
                }
            }
            if !touched {
                break;
            }
        }
        Ok(Box::new(score(&solved)))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        // Apply p1 to get absoluates
        // This can be a DFS from top left; the goal state is to get back to the start
        // having visited every position on the grid (count path length) without visiting
        // more than once
        // There's only so many valid moves at each turn
        Ok(Box::new(1))
    }
}

fn score(solved: &Grid<Trace>) -> usize {
    solved
        .iter()
        .map(|(y, x, t)| match t {
            Trace::V => 2,
            Trace::H => 3,
            Trace::TL => 5,
            Trace::TR => 7,
            Trace::BL => 11,
            Trace::BR => 13,
            _ => 0,
        } * (1 + y + (1000 * x)))
        .sum()
}

#[cfg(test)]
mod test {
    use super::*;
    use test_case::test_case;

    #[test_case(
        "...#..
......
F...F.
L..7..
......
...#..",
        290521
    )]
    #[test_case(
        "F-7
|#|
L-J",
        50104
    )]
    #[test_case(
        "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........",
        1853455
    )]
    fn p1(input: &str, exp: usize) {
        let solve = Solve::try_from(input.to_string()).unwrap();
        assert_eq!(
            format!("{}", solve.p1().unwrap()).parse::<usize>().unwrap(),
            exp
        );
    }
}
