//! Wet paint sinking level by itself, as far as it is too soft to hold its shape.
//!
//! Surface tension pulls ridges down and fills grooves. Paint moves only where that
//! pull is more than it can bear (its yield stress), and comes to rest within seconds,
//! sooner than the next mark. So a mark is followed by its paint at rest, and the steps
//! below are steps toward that rest, not moments on the paint clock.

use std::ops::Range;

use rayon::prelude::*;

use crate::canvas::Canvas;

/// How far beyond a mark's own cells paint may move, in cells.
const MARGIN: usize = 2;
/// Cells kept around those, whose height is needed but stays.
const BORDER: usize = 2;
/// Part of the way to level that the sharpest relief goes in one step. More than
/// 1/32 would overshoot.
const STEP: f32 = 1.0 / 36.0;
/// Most steps toward rest. Broad relief in soft paint would take more.
const STEPS: usize = 4000;
/// Paint counts as at rest when ridges this far apart are this near to it, both in
/// meters. The first is the spacing of brush marks.
const SPACING: f32 = 1.0e-3;
const NEAR: f32 = 5.0e-7;
/// Most of a cell's wet paint that may cross one of its sides before the pigments are
/// moved with it.
const CROSSES: f32 = 0.25;
/// Steps taken at least before that, since moving the pigments costs more than a step.
/// Meanwhile no more crosses the sides that are full.
const ROUND: usize = 12;
/// Paint that bears less than this takes uneven steps, in pascals. Stiffer paint may stop
/// partway, so it takes even ones.
const RUNNY: f32 = 1.0;
/// How many uneven steps make a cycle, and how far the largest is held back. Together
/// they go several times as far as even steps, and stay stable as a whole: the small ones
/// first smooth what the large ones would overshoot (Alexiades and others, 1996).
const CYCLE: usize = 8;
const HELD: f32 = 0.05;
/// Side of the patches that come to rest on their own, in cells. Most paint rests at
/// once, and a few places go on for long.
const PATCH: usize = 8;

/// A film this thin takes about a minute to settle into the weave, in meters, and half
/// as thin eight times as long. So high places keep a film instead of draining bare.
const CLINGS: f32 = 3.0e-6;

/// What levels, over a block of the canvas.
struct Block {
    columns: Range<usize>,
    rows: Range<usize>,
    /// Per row, the columns where paint may move, counted from the block's first.
    spans: Vec<Range<usize>>,
    /// Height of the surface, in meters.
    height: Vec<f32>,
    /// Wet paint that can move, in meters. None outside the spans.
    wet: Vec<f32>,
    /// Pull the paint can bear, in pascals.
    bears: Vec<f32>,
}

/// The length of each step of a cycle, where 1 is an even step.
fn cycle() -> [f32; CYCLE] {
    std::array::from_fn(|step| {
        let turn = (2 * step + 1) as f32 / (2 * CYCLE) as f32 * std::f32::consts::PI;
        // The cosine falls from 1 to -1, and the step grows with it.
        1.0 / (1.0 + HELD + (1.0 - HELD) * turn.cos())
    })
}

/// Which patches of a block something is true of.
#[derive(Clone)]
struct Patches {
    /// Patches in a row.
    wide: usize,
    on: Vec<bool>,
}

impl Patches {
    /// These patches and all that touch them.
    fn grown(&self) -> Self {
        let tall = self.on.len() / self.wide;
        let mut on = vec![false; self.on.len()];
        for at in (0..self.on.len()).filter(|&at| self.on[at]) {
            let (row, column) = (at / self.wide, at % self.wide);
            for row in row.saturating_sub(1)..(row + 2).min(tall) {
                let near = column.saturating_sub(1)..(column + 2).min(self.wide);
                on[row * self.wide..][near].fill(true);
            }
        }
        Self {
            wide: self.wide,
            on,
        }
    }

    fn join(&mut self, other: &Self) {
        for (on, other) in self.on.iter_mut().zip(&other.on) {
            *on |= other;
        }
    }

    fn any(&self) -> bool {
        self.on.contains(&true)
    }

    fn holds(&self, row: usize, column: usize) -> bool {
        self.on[row / PATCH * self.wide + column / PATCH]
    }

    /// The cells of a row that lie in them, within a span.
    fn cells(&self, row: usize, span: Range<usize>) -> impl Iterator<Item = usize> {
        let patches = &self.on[row / PATCH * self.wide..][..self.wide];
        patches
            .iter()
            .enumerate()
            .filter(|(_, on)| **on)
            .flat_map(move |(patch, _)| {
                (patch * PATCH).max(span.start)..((patch + 1) * PATCH).min(span.end)
            })
    }
}

/// Lets the paint around a mark come to rest.
pub(crate) fn level(canvas: &mut Canvas, mark: u32, bounds: kurbo::Rect, now: f32) {
    let Some(mut block) = Block::new(canvas, mark, bounds, now) else {
        return;
    };
    let mut flow = Flow {
        right: vec![0.0; block.height.len()],
        down: vec![0.0; block.height.len()],
        taken: vec![0.0; block.height.len() * canvas.pigments()],
        awake: block.patches(),
        crossed: block.patches(),
        step: 0,
    };
    // Uneven steps go about twice as far.
    let mut steps = if block.runny() { STEPS / 2 } else { STEPS };
    while steps > 0 && flow.awake.any() {
        block.settle(
            canvas.cell as f32,
            canvas.surface_tension(),
            &mut steps,
            &mut flow,
        );
        block.carry(canvas, &mut flow, now);
    }
}

/// Paint on its way from cell to cell.
struct Flow {
    /// What crossed the right side and the lower side of each cell since the pigments
    /// were last moved, in meters of thickness.
    right: Vec<f32>,
    down: Vec<f32>,
    /// Room for what each cell gives away of each pigment.
    taken: Vec<f32>,
    /// Patches that are not at rest, and those around them.
    awake: Patches,
    /// Patches that were awake since the pigments were last moved.
    crossed: Patches,
    /// Where it is in a cycle of uneven steps.
    step: usize,
}

impl Block {
    fn new(canvas: &Canvas, mark: u32, bounds: kurbo::Rect, now: f32) -> Option<Self> {
        let around = |from: f64, to: f64, end: usize| {
            let cell = |v: f64| (v / canvas.cell).max(0.0) as usize;
            let more = MARGIN + BORDER;
            cell(from).saturating_sub(more).min(end)..(cell(to) + 1 + more).min(end)
        };
        let columns = around(bounds.x0, bounds.x1, canvas.columns);
        let rows = around(bounds.y0, bounds.y1, canvas.rows);
        if columns.is_empty() || rows.is_empty() {
            return None;
        }
        let wide = columns.len();
        let touched: Vec<Range<usize>> = rows
            .clone()
            .into_par_iter()
            .map(|row| {
                let laid = |&column: &usize| canvas.laid_by(row * canvas.columns + column) == mark;
                let first = columns.clone().find(laid);
                let last = columns.clone().rev().find(laid);
                first.zip(last).map_or(0..0, |(first, last)| {
                    let (first, last) = (first - columns.start, last - columns.start);
                    first.saturating_sub(MARGIN)..(last + 1 + MARGIN).min(wide)
                })
            })
            .collect();
        let spans: Vec<_> = (0..rows.len())
            .map(|row| {
                let near = row.saturating_sub(MARGIN)..(row + MARGIN + 1).min(rows.len());
                near.map(|row| touched[row].clone())
                    .filter(|span| !span.is_empty())
                    .reduce(|a, b| a.start.min(b.start)..a.end.max(b.end))
                    .unwrap_or(0..0)
            })
            .collect();
        let cells: Vec<(f32, f32, f32)> = (0..rows.len() * wide)
            .into_par_iter()
            .with_min_len(1024)
            .map(|at| {
                let (row, column) = (at / wide, at % wide);
                let near = row.saturating_sub(BORDER)..(row + BORDER + 1).min(rows.len());
                if !near.clone().any(|row| {
                    let span = &spans[row];
                    (span.start..span.end + BORDER).contains(&(column + BORDER))
                        || (span.start..span.end + BORDER).contains(&column)
                }) {
                    return (0.0, 0.0, 0.0);
                }
                let index = (rows.start + row) * canvas.columns + columns.start + column;
                let height = canvas.support[index] + canvas.thickness(index);
                if !spans[row].contains(&column) {
                    return (height, 0.0, 0.0);
                }
                let (wet, bears) = canvas.can_move(index, now);
                (height, wet, bears)
            })
            .collect();
        Some(Self {
            columns,
            rows,
            spans,
            height: cells.iter().map(|c| c.0).collect(),
            wet: cells.iter().map(|c| c.1).collect(),
            bears: cells.iter().map(|c| c.2).collect(),
        })
    }

    /// Whether all of its paint is thin enough to take uneven steps.
    fn runny(&self) -> bool {
        self.bears.iter().all(|&bears| bears < RUNNY)
    }

    /// The patches where paint may move.
    fn patches(&self) -> Patches {
        let wide = self.columns.len().div_ceil(PATCH);
        let mut on = vec![false; wide * self.rows.len().div_ceil(PATCH)];
        for (row, span) in self.spans.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
            on[row / PATCH * wide..][span.start / PATCH..=(span.end - 1) / PATCH].fill(true);
        }
        Patches { wide, on }
    }

    /// Moves paint until all of it rests or until much has crossed somewhere.
    fn settle(&mut self, cell: f32, tension: f32, steps: &mut usize, flow: &mut Flow) {
        let wide = self.columns.len();
        let tall = self.rows.len();
        // How much such ridges still change in one step.
        let still = NEAR * STEP * (std::f32::consts::TAU * cell / SPACING).powi(4);
        let Flow {
            right,
            down,
            awake,
            crossed,
            step,
            ..
        } = flow;
        let runny = self.runny();
        let lengths = if runny { cycle() } else { [1.0; CYCLE] };
        let mut height = self.height.clone();
        let mut bend = vec![0.0f32; height.len()];
        let mut near = awake.grown();
        crossed.clone_from(awake);
        let last = steps.saturating_sub(ROUND);
        while *steps > 0 {
            *steps -= 1;
            let length = lengths[*step];
            *step = (*step + 1) % CYCLE;
            // Only the last step of a cycle tells whether paint rests.
            let tells = !runny || *step == 0;
            // How the surface bends. A steep slope bends less than its heights suggest.
            let slope = |from: usize, to: usize| {
                let rise = (height[to] - height[from]) / cell;
                rise / (1.0 + rise * rise).sqrt()
            };
            bend.par_chunks_mut(wide)
                .enumerate()
                .with_min_len(6)
                .for_each(|(row, bend)| {
                    for column in near.cells(row, 0..wide) {
                        let at = row * wide + column;
                        let mut sum = 0.0;
                        if column + 1 < wide {
                            sum += slope(at, at + 1);
                        }
                        if column > 0 {
                            sum += slope(at, at - 1);
                        }
                        if row + 1 < tall {
                            sum += slope(at, at + wide);
                        }
                        if row > 0 {
                            sum += slope(at, at - wide);
                        }
                        bend[column] = sum / cell;
                    }
                });
            // Paint flows toward where the surface bends upward most.
            let pull = |from: usize, to: usize| (bend[to] - bend[from]) / cell;
            let crosses = |from: usize, to: usize, sideways: f32, so_far: f32| {
                let (here, there) = (self.wet[from], self.wet[to]);
                if here <= 0.0 || there <= 0.0 {
                    return so_far;
                }
                let along = pull(from, to);
                let whole = (along * along + sideways * sideways).sqrt();
                let stress = tension * whole * 0.5 * (here + there);
                let bears = 0.5 * (self.bears[from] + self.bears[to]);
                if stress <= bears {
                    return so_far;
                }
                let source = if along > 0.0 { from } else { to };
                let left = (self.wet[source] + height[source] - self.height[source]).max(0.0);
                let slowed = left.powi(3) / (left.powi(3) + CLINGS.powi(3));
                let far = length * STEP * cell * cell * cell;
                let moved = far * along * (1.0 - bears / stress) * slowed;
                (so_far + moved).clamp(-CROSSES * there, CROSSES * here)
            };
            right
                .par_chunks_mut(wide)
                .zip(down.par_chunks_mut(wide))
                .enumerate()
                .with_min_len(6)
                .for_each(|(row, (right, down))| {
                    for column in awake.cells(row, self.spans[row].clone()) {
                        let at = row * wide + column;
                        // Nothing crosses into a patch at rest.
                        if column + 1 < wide && awake.holds(row, column + 1) {
                            let side = if row > 0 && row + 1 < tall {
                                let across = |at: usize| pull(at - wide, at + wide);
                                0.25 * (across(at) + across(at + 1))
                            } else {
                                0.0
                            };
                            right[column] = crosses(at, at + 1, side, right[column]);
                        }
                        if row + 1 < tall && awake.holds(row + 1, column) {
                            let side = if column > 0 && column + 1 < wide {
                                let across = |at: usize| pull(at - 1, at + 1);
                                0.25 * (across(at) + across(at + wide))
                            } else {
                                0.0
                            };
                            down[column] = crosses(at, at + wide, side, down[column]);
                        }
                    }
                });
            // For each patch, whether it still moves and whether a side is full.
            let states: Vec<(bool, bool)> = height
                .par_chunks_mut(wide * PATCH)
                .enumerate()
                .flat_map_iter(|(patch, heights)| {
                    let mut states = vec![(false, false); awake.wide];
                    for (line, height) in heights.chunks_mut(wide).enumerate() {
                        let row = patch * PATCH + line;
                        for column in awake.cells(row, self.spans[row].clone()) {
                            let at = row * wide + column;
                            let new = self.height[at] + gained(right, down, wide, at);
                            let across = right[at].abs().max(down[at].abs());
                            let (moves, full) = &mut states[column / PATCH];
                            *moves |= (new - height[column]).abs() >= still * length;
                            *full |= across >= 0.99 * CROSSES * self.wet[at].max(NEAR);
                            height[column] = new;
                        }
                    }
                    states
                })
                .collect();
            if tells {
                let moving = Patches {
                    wide: awake.wide,
                    on: states.iter().map(|&(moves, full)| moves || full).collect(),
                };
                let next = moving.grown();
                if next.on != awake.on {
                    *awake = next;
                    near = awake.grown();
                    crossed.join(awake);
                }
            }
            let full = states.iter().any(|&(_, full)| full);
            if !awake.any() || (full && tells && *steps <= last) {
                break;
            }
        }
    }

    /// Moves the pigments with the paint.
    fn carry(&mut self, canvas: &mut Canvas, flow: &mut Flow, now: f32) {
        let wide = self.columns.len();
        let pigments = canvas.pigments();
        let Flow {
            right,
            down,
            taken,
            crossed,
            ..
        } = flow;
        let mut cells = Vec::new();
        for (row, span) in self.spans.iter().enumerate() {
            let start = (self.rows.start + row) * canvas.columns + self.columns.start;
            let of_row = crossed.cells(row, span.clone());
            cells.extend(of_row.map(|column| (row * wide + column, start + column)));
        }
        // All paint leaves before any arrives, so none moves twice.
        for &(at, index) in &cells {
            let taken = &mut taken[at * pigments..][..pigments];
            taken.fill(0.0);
            let sides = sides(right, down, wide, at);
            let out: f32 = sides.iter().map(|side| side.max(0.0)).sum();
            if out > 0.0 {
                canvas.whole().drain(index, out, now, |pigment, thickness| {
                    taken[pigment] += thickness / out;
                });
            }
        }
        for &(at, index) in &cells {
            let sides = sides(right, down, wide, at);
            for (side, from) in sides.into_iter().zip([
                at + 1,
                at.wrapping_sub(1),
                at + wide,
                at.wrapping_sub(wide),
            ]) {
                if side < 0.0 {
                    for pigment in 0..pigments {
                        let thickness = -side * taken[from * pigments + pigment];
                        canvas.settle_on(index, pigment, thickness);
                    }
                }
            }
        }
        let canvas = &*canvas;
        let now: Vec<(f32, (f32, f32))> = cells
            .par_iter()
            .with_min_len(1024)
            .map(|&(_, index)| {
                let height = canvas.support[index] + canvas.thickness(index);
                (height, canvas.can_move(index, now))
            })
            .collect();
        for (&(at, _), (height, (wet, bears))) in cells.iter().zip(now) {
            (self.height[at], self.wet[at], self.bears[at]) = (height, wet, bears);
            (right[at], down[at]) = (0.0, 0.0);
        }
    }
}

/// What leaves a cell by its right, left, lower and upper side. Less than 0 arrives.
fn sides(right: &[f32], down: &[f32], wide: usize, at: usize) -> [f32; 4] {
    let left = if at.is_multiple_of(wide) {
        0.0
    } else {
        -right[at - 1]
    };
    let up = if at < wide { 0.0 } else { -down[at - wide] };
    [right[at], left, down[at], up]
}

fn gained(right: &[f32], down: &[f32], wide: usize, at: usize) -> f32 {
    -sides(right, down, wide, at).iter().sum::<f32>()
}

#[cfg(test)]
mod tests {
    use kurbo::Rect;

    use super::*;
    use crate::canvas::Opens;
    use crate::config::{Kind, Library};

    const CELL: f64 = 5.0e-5;
    /// Columns and rows, a whole number of ridges either way.
    const SIDE: usize = 96;

    /// Ridges as in Van Gogh's Le train bleu: 85 µm from top to bottom and 0.6 mm
    /// apart in 100 µm of paint, which bears this much, in pascals.
    fn ridges(yield_stress: f32, upright: bool) -> Canvas {
        let mut library = Library::default();
        let oil = include_str!("../../../configs/media/oil.toml");
        library.add(Kind::Medium, "oil", oil).unwrap();
        let smooth = "color = \"#ffffff\"\nwarp = 1000\nweft = 1000\nrelief = 0\nirregularity = 0";
        library.add(Kind::Surface, "smooth", smooth).unwrap();
        let crate::Model::Layers(mut medium) = library.media["oil"].model.clone() else {
            unreachable!()
        };
        // What the source of the numbers took.
        medium.surface_tension = 0.025;
        let surface = &library.surfaces["smooth"];
        let mut canvas = Canvas::new((SIDE, SIDE), CELL, surface, &medium, true, 1);
        let red = format!(
            "masstone = \"#c02020\"\nscattering = [1e4, 1e4, 1e4]\nyield_stress = {yield_stress}"
        );
        library.add(Kind::Pigment, "red", &red).unwrap();
        canvas.add_pigment(&library.pigments["red"]);
        for index in 0..SIDE * SIDE {
            let along = if upright { index % SIDE } else { index / SIDE };
            let turn = (along as f64 + 0.5) * CELL / 6.0e-4 * std::f64::consts::TAU;
            canvas.whole().open(index, 1, 0.0, Opens::Covering);
            canvas
                .whole()
                .lay(index, 0, 1.0e-4 + 4.25e-5 * turn.sin() as f32);
        }
        canvas
    }

    fn rest(canvas: &mut Canvas, now: f32) {
        let side = SIDE as f64 * CELL;
        level(canvas, 1, Rect::new(0.0, 0.0, side, side), now);
    }

    /// From top to bottom of the middle ridges, in micrometers.
    fn depth(canvas: &Canvas, upright: bool) -> f32 {
        let heights = (SIDE / 4..3 * SIDE / 4).map(|at| {
            let middle = SIDE / 2;
            let index = if upright {
                middle * SIDE + at
            } else {
                at * SIDE + middle
            };
            canvas.thickness(index)
        });
        let (low, high) = heights.fold((1.0f32, 0.0f32), |(a, b), h| (a.min(h), b.max(h)));
        (high - low) * 1.0e6
    }

    #[test]
    fn stiff_paint_holds_its_ridges_and_soft_paint_sinks_level() {
        for upright in [false, true] {
            let left = [400.0, 30.0, 2.0].map(|yield_stress| {
                let mut canvas = ridges(yield_stress, upright);
                let before = canvas.paint_volume();
                rest(&mut canvas, 0.0);
                let changed = (canvas.paint_volume() / before - 1.0).abs();
                assert!(changed < 1.0e-5, "volume changed by {changed}");
                depth(&canvas, upright)
            });
            assert!(left[0] > 80.0, "{left:?}");
            // 120 Pa holds 85 µm, and the depth held goes with what the paint bears.
            assert!((15.0..30.0).contains(&left[1]), "{left:?}");
            assert!(left[2] < 5.0, "{left:?}");
        }
    }

    #[test]
    fn paint_at_rest_stays_and_set_paint_never_moves() {
        let mut canvas = ridges(30.0, false);
        rest(&mut canvas, 0.0);
        let once = depth(&canvas, false);
        rest(&mut canvas, 0.0);
        let twice = depth(&canvas, false);
        assert!((once - twice).abs() < 1.0, "{once} then {twice}");

        let mut dry = ridges(2.0, false);
        let before = depth(&dry, false);
        rest(&mut dry, 1.0e7);
        assert_eq!(depth(&dry, false), before);
    }
}
