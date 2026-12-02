use rust_util::{Day, grid::Grid};
use std::{collections::HashSet, error::Error, fmt::Display};

#[derive(PartialEq)]
enum Tile {
    Tree,
    Ground,
}
impl From<char> for Tile {
    fn from(value: char) -> Self {
        match value {
            '#' => Tile::Tree,
            '.' => Tile::Ground,
            x => unreachable!("Invalid input given: {x:?}"),
        }
    }
}
impl Tile {
    pub fn is_tree<'a>(t: &'a &Tile) -> bool {
        match t {
            Tile::Tree => true,
            _ => false,
        }
    }
}
pub struct Solve {
    map: Grid<Tile>,
}
impl TryFrom<String> for Solve {
    type Error = Box<dyn Error>;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Ok(Solve {
            map: Grid::new_from(value),
        })
    }
}

impl Day for Solve {
    fn p1(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        // Need to count number of squares inside the map; that is
        // any given tree has 3 other squares equal distant from it.
        // Careful not to double count. Careful not to assume square map.
        //
        // If we 1 pass iterate we could always search to the right-down direction
        // treating each tree as the top left corner. That solves the double count
        //
        // Then we 'just' check each distance i from x+1 until x=width, verifying
        //    each of the following coords are a tree: (x+i,y); (x+i,y+i); (x,y+i)
        //    if so we count it.
        let mut tree_count: usize = 0;
        let w = self.map.width();
        for (y, x, tile) in self.map.iter() {
            if *tile == Tile::Ground {
                continue;
            }
            for i in 1..(w - x) {
                let tr = self.map.at(y, x + i).filter(Tile::is_tree).is_some();
                let br = self.map.at(y + i, x + i).filter(Tile::is_tree).is_some();
                let bl = self.map.at(y + i, x).filter(Tile::is_tree).is_some();
                if tr && br && bl {
                    tree_count += 1;
                }
            }
        }
        Ok(Box::new(tree_count))
    }

    fn p2(&self) -> Result<Box<dyn Display>, Box<dyn Error>> {
        let trees: Vec<(usize, usize)> = self
            .map
            .iter()
            .filter_map(|(y, x, t)| match t {
                Tile::Tree => Some((y, x)),
                Tile::Ground => None,
            })
            .collect();

        let mut seen: HashSet<[(usize, usize); 4]> = HashSet::new();
        for tl in 0..trees.len() {
            let (tl_y, tl_x) = trees[tl];

            for tr in (tl + 1)..trees.len() {
                let (tr_y, tr_x) = trees[tr];

                // Rotate the vector tl->tr (delta, flip, negate, add to each point)
                let dx = (tr_y as isize) - (tl_y as isize);
                let dy = -((tr_x as isize) - (tl_x as isize));
                let (v1_y, v1_x) = (tl_y as isize + dy, tl_x as isize + dx);
                let (v2_y, v2_x) = (tr_y as isize + dy, tr_x as isize + dx);
                if v1_y < 0 || v1_x < 0 || v2_y < 0 || v2_x < 0 {
                    continue;
                }
                let (v1_y, v1_x) = (v1_y as usize, v1_x as usize);
                let (v2_y, v2_x) = (v2_y as usize, v2_x as usize);

                let bv1 = self.map.at(v1_y, v1_x).filter(Tile::is_tree).is_some();
                let bv2 = self.map.at(v2_y, v2_x).filter(Tile::is_tree).is_some();
                if bv1 && bv2 {
                    let mut sq = [trees[tl], trees[tr], (v1_y, v1_x), (v2_y, v2_x)];
                    sq.sort();
                    seen.insert(sq);
                }
            }
        }
        Ok(Box::new(seen.len()))
    }
}
