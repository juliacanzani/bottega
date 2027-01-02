//! Force: what passes between the tool and the canvas.
//!
//! Crude on purpose. Paint leaves the brush, more of it into valleys than onto
//! ridges. The hairs lift wet paint from beneath, carry it along in bundles and
//! lay it down again; nothing is pushed aside.

use crate::bundle::Bundles;
use crate::canvas::Canvas;
use crate::contact::{Footprint, LANES};
use crate::noise::{ease, smooth};

/// Most that a valley raises a cell's share of the paint, and a ridge lowers
/// it, as a factor. By eye.
const MOST_UNEVEN: f64 = 4.0;
/// How full a tool is when its hairs begin to skip the valleys, against a full
/// load. By eye.
const DRY: f64 = 0.4;
/// Height between the places that barely touching hairs reach and those they
/// miss, in meters. By eye, for the weave of a primed canvas.
const GRAIN: f64 = 4.0e-5;
/// Length and width of the streaks that hairs miss for no reason of the surface,
/// in meters, and how much they count. By eye.
const STREAK: (f64, f64) = (0.008, 0.0004);
const PATCHY: f64 = 0.7;

/// The paint on the tool, by the canvas's planes.
pub struct Load {
    /// Of the paint it was loaded with, in cubic meters, bundle by bundle.
    pub volume: [f64; LANES],
    /// Pigment and its share of that volume.
    pub pigments: Vec<(usize, f64)>,
    /// Paint lifted from the canvas, in cubic meters: bundle by bundle, each with
    /// every pigment.
    pub lifted: Vec<f64>,
}

/// One press of the tool.
pub struct Press {
    /// How much of its load it gives up, as the exponent of what is left.
    pub yielded: f64,
    /// Share of the paint in its hairs that they let go of.
    pub let_go: f64,
    /// Wet paint that it lifts, in meters of thickness.
    pub lift: f64,
    /// On the paint clock, in seconds.
    pub now: f32,
    pub hiding_thickness: f64,
    /// How strongly it stirs wet paint in place of covering it, or 0.
    pub stirs: f64,
    /// Volume that fills the tool, in cubic meters.
    pub full: f64,
    /// Share of the paint lifted by one bundle that rubs off on the next.
    pub mingled: f64,
}

/// Room for working out one press, kept so that each press need not ask for
/// memory.
#[derive(Default)]
pub struct Scratch {
    /// Each cell's share on a level canvas.
    evens: Vec<f64>,
    shares: Vec<f64>,
    /// What each bundle lets go of over a cell of whole share, in meters of each
    /// pigment.
    given: Vec<f32>,
}

/// Share of a cell that hairs reach: all of it where they touch firmly, and only
/// what stands high where they barely do.
fn grip(touch: f64, high: f64) -> f64 {
    if touch >= 1.0 {
        return 1.0;
    }
    if touch <= 0.0 {
        return 0.0;
    }
    ease((2.0 * touch - 0.5 + high).clamp(0.0, 1.0))
}

/// Most that bundles trade in one go, which keeps the trade steady.
const MOST_MINGLED: f64 = 0.25;

/// Lets bundles that lie side by side rub lifted paint off on one another. What
/// one gives the other takes, and bundles with as much paint for their size
/// trade it evenly.
fn mingle(lifted: &mut [f64], pigments: usize, share: f64, bundles: &Bundles) {
    let times = (share / MOST_MINGLED).ceil();
    for _ in 0..times as usize {
        for pair in bundles.order.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (wide, next) = (bundles.area[a], bundles.area[b]);
            if wide + next <= 0.0 {
                continue;
            }
            for pigment in 0..pigments {
                let (a, b) = (a * pigments + pigment, b * pigments + pigment);
                let moved = share / times * (lifted[a] * next - lifted[b] * wide) / (wide + next);
                lifted[a] -= moved;
                lifted[b] += moved;
            }
        }
    }
}

/// Exchanges paint over the footprint. Paint that falls outside the canvas is
/// lost.
pub fn exchange(
    canvas: &mut Canvas,
    mark: u32,
    load: &mut Load,
    press: &Press,
    bundles: &Bundles,
    footprint: &Footprint,
    Scratch {
        evens,
        shares,
        given,
    }: &mut Scratch,
) {
    if footprint.total <= 0.0 {
        return;
    }
    let (columns, rows) = (canvas.columns as i64, canvas.rows as i64);
    let on_canvas = |x: i64, y: i64| {
        (x >= 0 && y >= 0 && x < columns && y < rows).then(|| (y * columns + x) as usize)
    };
    // Each cell's share, more in valleys and less on ridges.
    let mut lanes = [0.0_f64; LANES];
    shares.clear();
    evens.clear();
    // Hairs short of paint skip the valleys, as those that barely touch do. A
    // tool without paint of its own only blends.
    let loaded = load.volume.iter().sum::<f64>() > 0.0;
    let wet: [f64; LANES] = std::array::from_fn(|lane| {
        let whole = DRY * press.full * bundles.area[lane];
        if loaded && whole > 0.0 {
            (load.volume[lane] / whole).min(1.0)
        } else {
            1.0
        }
    });
    shares.extend(footprint.cells.iter().map(|cell| {
        let Some(index) = on_canvas(cell.column, cell.row) else {
            lanes[cell.bundle] += cell.share * cell.touch;
            evens.push(cell.share * cell.touch);
            return cell.share * cell.touch;
        };
        {
            canvas.open(index, mark, press.now, press.stirs > 0.0);
            let standing = f64::from(canvas.standing(index));
            let touch = cell.touch * wet[cell.bundle];
            let chance = if touch < 1.0 {
                let (along, across) = cell.place;
                PATCHY * (smooth(u64::from(mark), across / STREAK.1, along / STREAK.0) - 0.5)
            } else {
                0.0
            };
            let even = cell.share * grip(touch, standing / GRAIN + chance);
            lanes[cell.bundle] += even;
            evens.push(even);
            even * (-standing / press.hiding_thickness)
                .exp()
                .clamp(1.0 / MOST_UNEVEN, MOST_UNEVEN)
        }
    }));
    let cell_area = canvas.cell * canvas.cell;
    // Valleys and ridges only move paint about.
    let level = lanes.iter().sum::<f64>() / shares.iter().sum::<f64>().max(f64::MIN_POSITIVE);
    let mut taken = [0.0_f64; LANES];
    for (cell, share) in footprint.cells.iter().zip(&mut *shares) {
        *share *= level;
        let (beside, part) = cell.beside;
        taken[cell.bundle] += *share * (1.0 - part);
        taken[beside] += *share * part;
    }
    // What each bundle lays over a cell of whole share, in meters. A bundle that
    // touches less than its part of the contact keeps the rest of its paint.
    let mut laid = [0.0_f64; LANES];
    // What the bundles lay as one while the tool is only set down.
    let mut pooled = 0.0;
    for lane in 0..LANES {
        let whole = bundles.area[lane] * footprint.total;
        if taken[lane] <= 0.0 || whole <= 0.0 {
            continue;
        }
        let released = 1.0 - (-press.yielded * bundles.pace[lane]).exp();
        let per_share = released * (1.0 / whole).min(1.0 / released / taken[lane]);
        let held = load.volume[lane];
        load.volume[lane] = (held - held * per_share * taken[lane]).max(0.0);
        laid[lane] = footprint.lined * held * per_share / cell_area;
        pooled += (1.0 - footprint.lined) * held * per_share * taken[lane] / cell_area;
    }
    if pooled > 0.0 {
        let pooled = pooled / taken.iter().sum::<f64>();
        laid.iter_mut().for_each(|laid| *laid += pooled);
    }

    let pigments = load.lifted.len() / LANES;
    mingle(&mut load.lifted, pigments, press.mingled, bundles);
    // The hairs let go of paint lifted before this press, never in the same
    // place.
    given.clear();
    let held = load.lifted.chunks_mut(pigments.max(1));
    for ((held, lane), area) in held.zip(lanes).zip(bundles.area) {
        // One that barely touches does not pour everything into a cell or two.
        let over = lane.max(0.5 * area * footprint.total);
        given.extend(held.iter_mut().map(|paint| {
            // A bundle that touches nothing keeps its paint.
            if lane <= 0.0 {
                return 0.0;
            }
            let gone = *paint * press.let_go;
            *paint -= gone * (lane / over);
            (gone / over / cell_area) as f32
        }));
    }
    for ((cell, &even), &share) in footprint.cells.iter().zip(&*evens).zip(&*shares) {
        let lane = cell.bundle;
        let Some(index) = on_canvas(cell.column, cell.row) else {
            continue;
        };
        if share <= 0.0 {
            continue;
        }
        let (beside, part) = cell.beside;
        let own = laid[lane] * (1.0 - part) + laid[beside] * part;
        let lane = lane * pigments..(lane + 1) * pigments;
        let held = &mut load.lifted[lane.clone()];
        let take = |pigment: usize, thickness: f32| {
            held[pigment] += f64::from(thickness) * cell_area;
        };
        if press.stirs > 0.0 {
            let share = 1.0 - (-press.stirs * even).exp();
            canvas.stir(index, share as f32, press.now, take);
        } else {
            canvas.lift(index, (press.lift * even) as f32, press.now, take);
        }
        for (pigment, &thickness) in given[lane].iter().enumerate() {
            if thickness > 0.0 {
                canvas.lay(index, pigment, thickness * even as f32);
                canvas.note_even(index, thickness * even as f32);
            }
        }
        for &(pigment, part) in &load.pigments {
            canvas.lay(index, pigment, (own * share * part) as f32);
        }
        canvas.note_even(index, (own * even) as f32);
    }
}
