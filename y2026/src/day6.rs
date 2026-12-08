use rust_util::Day;
use std::{collections::HashMap, error::Error, fmt::Display};

#[derive(Hash, PartialEq, Eq, PartialOrd, Ord)]
struct Id(usize);
pub struct Solve {
    edges: HashMap<Id, Vec<Id>>,
}
fn from_line(l: &str) -> (Id, Vec<Id>) {
    //id-id,...
    let (lhs, rhs) = l.split_once("-").unwrap();
    let lhs_id = lhs.parse::<usize>().unwrap();
    let rh_ids = rhs
        .split(",")
        .map(|v| Id(v.parse::<usize>().unwrap()))
        .collect();
    (Id(lhs_id), rh_ids)
}

impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Solve {
            edges: value.lines().map(from_line).collect(),
        })
    }
}
impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        Ok(Box::new(1))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        Ok(Box::new(1))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn example() {
        /*
        4--9--2
        |  |  |
        1--6--5
        |  |  |
        3--8--7

        What makes something the middle?
        - It's not edge degrees, albeit anything can have at most 4 connections since its all
          on a 2D grid.
        - The question presumes/states:
          - The grid has an odd sidelength, to have an exact singular middle.
          - It's a square
          - Lights are connected _orthogonally adjacent_ so connections are always one unit on
            the grid.

        That last point is important because I think that gives us options for finding the middle:
        - The grid should have a dense connection to an edge, no gaps. Gaps could exist elsewhere in the grid still.
        - Finding 4 corners should mean the center is indeed the simple center point.
        - The 2 furthest points are the corners; and they also have equal distance for the other two. So we could find the 4 points furthest from each other, and then find the one point eqi-distant to all 4 -> that's the center.

        1pass: we fill in reverse adjacencies (6->9 fil 9 -> 6) & collect all unique ids
        2pass: for each Id find it's furthest point from it, save dist -> [(idA, idB)]
        3pass: collect max(dist) -> should be 2 pairs (if order independent dedupe)
        4pass: iterate through every point once and measure distance to each corner point, stop when all 4 equal and bail when any 2+ aren't. Reduce storage/extra measuring.

        So what are the unknowns still?
        - Getting distance from adjacency would require an A* search atm unless we materialize and normalize the grid so everything becomes manhattan. That would be expensive to run A* on every point
          - our grid utility is materialized not adjacency style so it won't be dense

        So then how do we construct the grid easily without knowing bounds?
        */
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"
        .to_string();
        let solve = Solve::try_from(input).unwrap();
        assert_eq!(
            format!("{}", solve.p1().unwrap()).parse::<i64>().unwrap(),
            6
        );
        assert_eq!(
            format!("{}", solve.p2().unwrap()).parse::<i64>().unwrap(),
            1
        );
    }
}
