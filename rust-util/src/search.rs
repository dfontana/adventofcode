use std::{
  cmp::Reverse,
  collections::{BinaryHeap, HashMap},
  hash::Hash,
};

use crate::grid::{Dir, Grid};

pub trait Boundry {
  fn is_bound(&self) -> bool;
}
pub trait Cost {
  fn cost(&self) -> usize;
}
impl Cost for usize {
  fn cost(&self) -> usize {
    *self
  }
}
impl Boundry for usize {
  fn is_bound(&self) -> bool {
    false
  }
}

/// Find the cheapest path from the top left to the bottom right using cardinal steps.
/// Pay for each tile entered, excluding the start. Panics if there is no path;
/// use [`try_dijkstra`] when disconnection is expected.
pub fn dijkstra<T>(grid: &Grid<T>) -> usize
where
  T: Cost + Boundry,
{
  try_dijkstra(grid).expect("Did not find path to target")
}

/// Like `dijkstra`, but return `None` for a blocked endpoint or disconnected grid.
pub fn try_dijkstra<T: Cost + Boundry>(grid: &Grid<T>) -> Option<usize> {
  if grid.at(0, 0)?.is_bound() {
    return None;
  }
  let goal = grid.bottom_right();
  if grid.at(goal.0, goal.1)?.is_bound() {
    return None;
  }
  dijkstra_from(
    (0, 0),
    |pos| pos == goal,
    |(y, x)| {
      [Dir::N, Dir::S, Dir::W, Dir::E]
        .into_iter()
        .filter_map(move |dir| {
          let (pos, tile) = grid.at_step(y, x, 1, &dir)?;
          if tile.is_bound() {
            return None;
          }
          Some((pos, tile.cost()))
        })
    },
  )
}

/// Search between the same corners as [`dijkstra`], with custom movement rules.
/// The caller handles walls and supplies `((row, column, state), edge_cost)`
/// for each legal move. Panics if there is no path.
pub fn dijkstra_with<'a, T, S, F, I>(grid: &'a Grid<T>, initial: S, neighbors: F) -> usize
where
  S: Copy + Eq + Hash + Ord,
  F: Fn(&'a Grid<T>, usize, usize, S) -> I,
  I: IntoIterator<Item = ((usize, usize, S), usize)>,
{
  dijkstra_from(
    (0, 0, initial),
    |(y, x, _)| (y, x) == grid.bottom_right(),
    |(y, x, state)| neighbors(grid, y, x, state),
  )
  .expect("Did not find path to target")
}

/// Find the minimum cost to any goal, or `None` if no goal is reachable
/// within `usize` cost. Each neighbor is a `(state, edge_cost)` pair.
/// Include everything that affects future moves in the state.
pub fn dijkstra_from<S, I>(
  start: S,
  is_goal: impl Fn(S) -> bool,
  neighbors: impl Fn(S) -> I,
) -> Option<usize>
where
  S: Copy + Eq + Hash + Ord,
  I: IntoIterator<Item = (S, usize)>,
{
  let mut dists = HashMap::from([(start, 0usize)]);
  let mut q = BinaryHeap::from([Reverse((0usize, start))]);

  while let Some(Reverse((cost, state))) = q.pop() {
    if cost > dists[&state] {
      continue;
    }
    if is_goal(state) {
      return Some(cost);
    }

    for (next, step_cost) in neighbors(state) {
      let Some(next_cost) = cost.checked_add(step_cost) else {
        continue;
      };
      if dists.get(&next).is_none_or(|&best| next_cost < best) {
        dists.insert(next, next_cost);
        q.push(Reverse((next_cost, next)));
      }
    }
  }
  None
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn cardinal_steps_can_continue_straight_and_exclude_start_cost() {
    let grid = Grid::new(vec![vec![9, 1, 2, 3]]);
    assert_eq!(dijkstra(&grid), 6);
  }

  #[test]
  fn only_finalized_goals_count() {
    let edges = [vec![(1, 9), (2, 2)], vec![], vec![(0, 0), (1, 1)]];
    let search = |goal| dijkstra_from(0usize, |i| i == goal, |i| edges[i].iter().copied());
    assert_eq!(search(0), Some(0));
    assert_eq!(search(1), Some(3));
    assert_eq!(search(3), None);
  }
}
