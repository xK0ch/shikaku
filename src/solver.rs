use crate::game::{Clue, Coord, Puzzle, Rect};

/// Default node budget for [`solve`]. Picked so that even the worst case on a
/// 40x40 board stays in the low hundreds of milliseconds. If a search exceeds
/// the budget without confirming uniqueness, the puzzle is reported as
/// [`SolveResult::Multiple`] (a conservative classification: the generator
/// will simply discard the candidate and try another tiling).
pub const DEFAULT_MAX_NODES: usize = 100_000;

#[derive(Debug, PartialEq, Eq)]
pub enum SolveResult {
    None,
    Unique(Vec<Rect>),
    Multiple,
}

pub fn solve(puzzle: &Puzzle) -> SolveResult {
    solve_with_budget(puzzle, DEFAULT_MAX_NODES)
}

pub fn solve_with_budget(puzzle: &Puzzle, max_nodes: usize) -> SolveResult {
    let total_cells = puzzle.rows * puzzle.cols;
    let clue_sum: usize = puzzle.clues.iter().map(|c| c.value).sum();
    if clue_sum != total_cells {
        return SolveResult::None;
    }

    let mut clue_options: Vec<(Clue, Vec<Rect>)> = puzzle
        .clues
        .iter()
        .map(|c| (*c, candidates_for_clue(puzzle, c)))
        .collect();

    if clue_options.iter().any(|(_, opts)| opts.is_empty()) {
        return SolveResult::None;
    }

    clue_options.sort_by_key(|(_, opts)| opts.len());

    let mut search = Search {
        clue_options: &clue_options,
        cols: puzzle.cols,
        placed: Vec::with_capacity(clue_options.len()),
        covered: vec![false; total_cells],
        solutions: Vec::new(),
        nodes_left: max_nodes,
        budget_exhausted: false,
    };
    search.backtrack(0);

    if search.budget_exhausted && search.solutions.len() < 2 {
        return SolveResult::Multiple;
    }
    match search.solutions.len() {
        0 => SolveResult::None,
        1 => SolveResult::Unique(search.solutions.swap_remove(0)),
        _ => SolveResult::Multiple,
    }
}

struct Search<'a> {
    clue_options: &'a [(Clue, Vec<Rect>)],
    cols: usize,
    placed: Vec<Rect>,
    covered: Vec<bool>,
    solutions: Vec<Vec<Rect>>,
    nodes_left: usize,
    budget_exhausted: bool,
}

impl Search<'_> {
    fn done(&self) -> bool {
        self.budget_exhausted || self.solutions.len() >= 2
    }

    fn backtrack(&mut self, idx: usize) {
        if self.done() {
            return;
        }
        if self.nodes_left == 0 {
            self.budget_exhausted = true;
            return;
        }
        self.nodes_left -= 1;
        if idx == self.clue_options.len() {
            self.solutions.push(self.placed.clone());
            return;
        }
        for rect in &self.clue_options[idx].1 {
            if rect.cells().any(|cell| self.covered[self.index(cell)]) {
                continue;
            }
            self.mark(rect, true);
            self.placed.push(*rect);
            self.backtrack(idx + 1);
            self.placed.pop();
            self.mark(rect, false);
            if self.done() {
                return;
            }
        }
    }

    fn index(&self, (r, c): Coord) -> usize {
        r * self.cols + c
    }

    fn mark(&mut self, rect: &Rect, value: bool) {
        for cell in rect.cells() {
            let index = self.index(cell);
            self.covered[index] = value;
        }
    }
}

pub(crate) fn candidates_for_clue(puzzle: &Puzzle, clue: &Clue) -> Vec<Rect> {
    let mut result = Vec::new();
    let value = clue.value;
    let (cr, cc) = clue.at;

    for h in 1..=value {
        if !value.is_multiple_of(h) {
            continue;
        }
        let w = value / h;
        if h > puzzle.rows || w > puzzle.cols {
            continue;
        }

        let row_start_min = cr.saturating_sub(h - 1);
        let row_start_max = cr.min(puzzle.rows - h);
        let col_start_min = cc.saturating_sub(w - 1);
        let col_start_max = cc.min(puzzle.cols - w);

        for rs in row_start_min..=row_start_max {
            for cs in col_start_min..=col_start_max {
                let rect = Rect::new(rs, cs, rs + h - 1, cs + w - 1);
                let hits_other_clue = puzzle
                    .clues
                    .iter()
                    .any(|c2| c2.at != clue.at && rect.contains(c2.at));
                if !hits_other_clue {
                    result.push(rect);
                }
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unique_solution_for_known_4x4() {
        let p = Puzzle::fallback();
        let result = solve(&p);
        assert!(matches!(result, SolveResult::Unique(_)), "expected unique, got {result:?}");
    }

    #[test]
    fn solution_covers_every_cell_exactly_once() {
        let p = Puzzle::fallback();
        let SolveResult::Unique(rects) = solve(&p) else {
            panic!("expected unique");
        };
        let mut covered = vec![0u32; p.rows * p.cols];
        for (r, c) in rects.iter().flat_map(Rect::cells) {
            covered[r * p.cols + c] += 1;
        }
        assert!(covered.iter().all(|&n| n == 1));
    }

    #[test]
    fn exhausted_budget_counts_as_multiple() {
        let p = Puzzle::fallback();
        assert_eq!(solve_with_budget(&p, 1), SolveResult::Multiple);
        assert!(matches!(solve_with_budget(&p, 100), SolveResult::Unique(_)));
    }

    #[test]
    fn no_solution_when_clue_sum_mismatches_grid() {
        let p = Puzzle {
            rows: 4,
            cols: 4,
            clues: vec![Clue { at: (0, 0), value: 5 }],
        };
        assert_eq!(solve(&p), SolveResult::None);
    }

    #[test]
    fn multiple_solutions_when_under_constrained() {
        let p = Puzzle {
            rows: 2,
            cols: 2,
            clues: vec![
                Clue { at: (0, 0), value: 2 },
                Clue { at: (1, 1), value: 2 },
            ],
        };
        assert_eq!(solve(&p), SolveResult::Multiple);
    }

    #[test]
    fn candidates_respect_grid_and_other_clues() {
        let p = Puzzle::fallback();
        let candidates = candidates_for_clue(&p, &Clue { at: (0, 0), value: 2 });
        assert!(candidates.iter().all(|r| r.area() == 2));
        assert!(candidates.iter().all(|r| r.contains((0, 0))));
        assert!(candidates.iter().all(|r| !r.contains((0, 1))));
    }
}
