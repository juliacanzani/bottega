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
const STEPS: usize = 2000;
/// Paint counts as at rest when ridges this far apart are this near to it, both in
/// meters. The first is the spacing of brush marks.
const SPACING: f32 = 6.0e-4;
const NEAR: f32 = 5.0e-7;
/// Most of a cell's wet paint that may cross one of its sides before the pigments are
/// moved with it.
const CROSSES: f32 = 0.25;
/// Steps taken at least before that, since moving the pigments costs more than a step.
/// Meanwhile no more crosses the sides that are full.
const ROUND: usize = 12;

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

/// Lets the paint around a mark come to rest.
pub(crate) fn level(canvas: &mut Canvas, mark: u32, bounds: kurbo::Rect, now: f32) {
    let mut steps = STEPS;
    while steps > 0 {
        let Some(block) = Block::new(canvas, mark, bounds, now) else {
            return;
        };
        let (right, down) = block.settle(canvas.cell as f32, canvas.surface_tension(), &mut steps);
        block.carry(canvas, &right, &down, now);
    }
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

    /// Moves paint until it rests, which leaves no steps, or until much has crossed
    /// somewhere. Returns what crossed the right side and the lower
    /// side of each cell in all, in meters of thickness.
    fn settle(&self, cell: f32, tension: f32, steps: &mut usize) -> (Vec<f32>, Vec<f32>) {
        let wide = self.columns.len();
        let tall = self.rows.len();
        // How much such ridges still change in one step.
        let still = NEAR * STEP * (std::f32::consts::TAU * cell / SPACING).powi(4);
        let mut height = self.height.clone();
        let blank = vec![0.0f32; height.len()];
        let (mut right, mut down) = (blank.clone(), blank.clone());
        let (mut bend, mut next_right, mut next_down) = (blank.clone(), blank.clone(), blank);
        let reach = |row: usize, more: usize| {
            let near = row.saturating_sub(more)..(row + more + 1).min(tall);
            near.map(|row| self.spans[row].clone())
                .filter(|span| !span.is_empty())
                .reduce(|a, b| a.start.min(b.start)..a.end.max(b.end))
                .map_or(0..0, |s| {
                    s.start.saturating_sub(more)..(s.end + more).min(wide)
                })
        };
        let bends: Vec<_> = (0..tall).map(|row| reach(row, 1)).collect();
        let last = steps.saturating_sub(ROUND);
        while *steps > 0 {
            *steps -= 1;
            // How the surface bends. A steep slope bends less than its heights suggest.
            let slope = |from: usize, to: usize| {
                let rise = (height[to] - height[from]) / cell;
                rise / (1.0 + rise * rise).sqrt()
            };
            bend.par_chunks_mut(wide)
                .enumerate()
                .with_min_len(16)
                .for_each(|(row, bend)| {
                    for column in bends[row].clone() {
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
                let moved = STEP * cell * cell * cell * along * (1.0 - bears / stress) * slowed;
                (so_far + moved).clamp(-CROSSES * there, CROSSES * here)
            };
            let across = |at: usize, by: usize, inside: bool| {
                if inside { pull(at - by, at + by) } else { 0.0 }
            };
            next_right
                .par_chunks_mut(wide)
                .zip(next_down.par_chunks_mut(wide))
                .enumerate()
                .with_min_len(16)
                .for_each(|(row, (next_right, next_down))| {
                    for column in self.spans[row].clone() {
                        let at = row * wide + column;
                        let (level, upright) =
                            (column > 0 && column + 1 < wide, row > 0 && row + 1 < tall);
                        if column + 1 < wide {
                            let beside = column + 2 < wide || level;
                            let side = if beside && upright {
                                0.25 * (across(at, wide, true) + across(at + 1, wide, true))
                            } else {
                                0.0
                            };
                            next_right[column] = crosses(at, at + 1, side, right[at]);
                        }
                        if row + 1 < tall {
                            let side = if level {
                                0.25 * (across(at, 1, true) + across(at + wide, 1, true))
                            } else {
                                0.0
                            };
                            next_down[column] = crosses(at, at + wide, side, down[at]);
                        }
                    }
                });
            std::mem::swap(&mut right, &mut next_right);
            std::mem::swap(&mut down, &mut next_down);
            let (most, full) = height
                .par_chunks_mut(wide)
                .enumerate()
                .with_min_len(16)
                .map(|(row, height)| {
                    let (mut most, mut full) = (0.0f32, false);
                    for column in self.spans[row].clone() {
                        let at = row * wide + column;
                        let new = self.height[at] + gained(&right, &down, wide, at);
                        most = most.max((new - height[column]).abs());
                        height[column] = new;
                        let crossed = right[at].abs().max(down[at].abs());
                        full |= crossed > 0.0 && crossed >= 0.99 * CROSSES * self.wet[at];
                    }
                    (most, full)
                })
                .reduce(|| (0.0, false), |a, b| (a.0.max(b.0), a.1 || b.1));
            if full && *steps <= last {
                break;
            }
            if most < still && !full {
                *steps = 0;
            }
        }
        (right, down)
    }

    /// Moves the pigments with the paint.
    fn carry(&self, canvas: &mut Canvas, right: &[f32], down: &[f32], now: f32) {
        let wide = self.columns.len();
        let pigments = canvas.pigments();
        let index = |at: usize| {
            (self.rows.start + at / wide) * canvas.columns + self.columns.start + at % wide
        };
        let indices: Vec<(usize, usize)> = self
            .spans
            .iter()
            .enumerate()
            .flat_map(|(row, span)| span.clone().map(move |column| row * wide + column))
            .map(|at| (at, index(at)))
            .collect();
        // All paint leaves before any arrives, so none moves twice.
        let mut taken = vec![0.0f32; self.height.len() * pigments];
        for &(at, index) in &indices {
            let sides = sides(right, down, wide, at);
            let out: f32 = sides.iter().map(|side| side.max(0.0)).sum();
            if out > 0.0 {
                let taken = &mut taken[at * pigments..][..pigments];
                canvas.drain(index, out, now, |pigment, thickness| {
                    taken[pigment] += thickness / out;
                });
            }
        }
        for &(at, index) in &indices {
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
    use crate::config::{Kind, Library, Model};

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
        let Model::Oil(mut medium) = library.media["oil"].model.clone() else {
            panic!("expected the oil config");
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
            canvas.open(index, 1, 0.0, Opens::Covering);
            canvas.lay(index, 0, 1.0e-4 + 4.25e-5 * turn.sin() as f32);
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
