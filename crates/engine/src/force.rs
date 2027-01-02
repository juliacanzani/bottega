//! Force: what passes between the tool and the canvas.
//!
//! Crude on purpose. Paint leaves the brush, more of it into valleys than onto
//! ridges. The hairs lift wet paint from beneath, carry it along in bundles and
//! lay it down again. Wet paint that stands higher than the plane they press on they
//! push along ahead of them.

use crate::bundle::Bundles;
use crate::canvas::{Canvas, Opens};
use crate::contact::{Cell, Footprint, LANES, SECTIONS, around};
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

/// Share of the paint above the tips of the hairs that cannot pass between them. By eye.
const BLOCKED: f64 = 0.7;
/// Distance from the sides of the tool within which most of what it pushes slides off to
/// them, in meters. By eye.
const SLIDES: f64 = 0.002;
/// Share of the paint a dab could squeeze out that does not rise between the hairs
/// instead. By eye.
const SQUEEZED: f64 = 0.6;
/// Every so many cells, the paint beneath the tool is asked how stiff it is.
const ASKED: usize = 7;

/// The paint on the tool, by the canvas's planes.
pub struct Load {
    /// Of the paint it was loaded with, in cubic meters, bundle by bundle.
    pub volume: [f64; LANES],
    /// Pigment and its share of that volume.
    pub pigments: Vec<(usize, f64)>,
    /// Paint lifted from the canvas, in cubic meters: by part of the contact, in each
    /// bundle by bundle, and in those every pigment.
    pub lifted: Vec<f64>,
    /// Paint that gathers ahead of the tool, in cubic meters: bundle by bundle, each
    /// with every pigment.
    pub pushed: Vec<f64>,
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
    /// Whether it moves on, or is only set down.
    pub drags: bool,
    /// Lifted paint that soaks into the whole tool, in cubic meters.
    pub soaks: f64,
    /// How strongly it pushes along wet paint that stands in its way, or 0.
    pub pushes: f64,
    /// Paint that the tip of a hair leaves beneath it, in meters for each pascal that the
    /// paint bears.
    pub rides: f64,
    /// Paint that stays beneath the whole tool as it is set down, in meters for each pascal
    /// that the paint bears.
    pub holds: f64,
    /// Share of the furrows that hairs cut before the next press.
    pub cuts: f64,
    /// Half the width of the contact, in meters.
    pub half_width: f64,
    /// Share of what it pushes that its outermost hairs spill out at the sides.
    pub spills: f64,
}

/// Room for working out one press, kept so that each press need not ask for
/// memory.
#[derive(Default)]
pub struct Scratch {
    /// Each cell's share on a level canvas.
    evens: Vec<f64>,
    shares: Vec<f64>,
    /// How high each cell on the canvas stands, in meters.
    heights: Vec<Option<f64>>,
    /// Each cell's share of what the hairs carry.
    fills: Vec<f64>,
    /// What the hairs let go of over a cell of whole share, in meters of each
    /// pigment, in the order of the paint they lifted.
    given: Vec<f32>,
    /// What the hairs cut from one cell, by pigment, in meters.
    cut: Vec<(usize, f32)>,
    /// What spills at either side, by pigment, in cubic meters.
    spilled: Vec<f64>,
}

/// What a cell's height makes of its share of the paint, by how many times the paint
/// that hides relief it stands above the rest.
fn uneven(high: f64) -> f64 {
    (-high).exp().clamp(1.0 / MOST_UNEVEN, MOST_UNEVEN)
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
    let carried = |pigment: &usize| {
        lifted
            .iter()
            .skip(*pigment)
            .step_by(pigments)
            .any(|&v| v > 0.0)
    };
    let carried: Vec<usize> = (0..pigments).filter(carried).collect();
    let times = (share / MOST_MINGLED).ceil();
    for _ in 0..times as usize {
        for pair in bundles.order.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (wide, next) = (bundles.area[a], bundles.area[b]);
            if wide + next <= 0.0 {
                continue;
            }
            for &pigment in &carried {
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
        heights,
        fills,
        given,
        cut,
        spilled,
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
    // The plane they press on: the mean height beneath them.
    heights.clear();
    let (mut piled, mut touched) = (0.0, 0.0);
    // Hairs short of paint skip the valleys, as those that barely touch do. A
    // tool without paint of its own only blends.
    let loaded = load.volume.iter().sum::<f64>() > 0.0;
    let opens = if press.stirs > 0.0 {
        Opens::Stirring
    } else if loaded {
        Opens::Covering
    } else {
        Opens::Dragging
    };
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
            heights.push(None);
            return cell.share * cell.touch;
        };
        {
            canvas.open(index, mark, press.now, opens);
            let standing = f64::from(canvas.standing(index));
            let height = f64::from(canvas.around(index)) + standing;
            heights.push(Some(height));
            piled += cell.share * cell.touch * height;
            touched += cell.share * cell.touch;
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
            even * uneven(standing / press.hiding_thickness)
        }
    }));
    // Stiff paint holds the hairs up. Soft paint lets them down toward the ground.
    let (mut deep, mut bears, mut asked) = (0.0, 0.0, 0.0);
    for cell in footprint.cells.iter().step_by(ASKED) {
        if let Some(index) = on_canvas(cell.column, cell.row) {
            let (wet, stiff) = canvas.can_move(index, press.now);
            deep += f64::from(wet);
            bears += f64::from(wet * stiff);
            asked += 1.0;
        }
    }
    let left = press.rides * bears / deep.max(f64::MIN_POSITIVE);
    let sunk = (deep / f64::max(asked, 1.0) - left).max(0.0);
    let plane = piled / touched.max(f64::MIN_POSITIVE);
    // Hairs full of paint of their own ride on it.
    let bites = |lane: usize| {
        if loaded { 1.0 - wet[lane] } else { 1.0 }
    };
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

    let pigments = load.lifted.len() / LANES / SECTIONS;
    if pigments > 0 {
        mingle(&mut load.pushed, pigments, press.mingled, bundles);
        for lifted in load.lifted.chunks_mut(LANES * pigments) {
            if lifted.iter().any(|&paint| paint > 0.0) {
                mingle(lifted, pigments, press.mingled, bundles);
            }
        }
    }
    // What they carry hardly stays on what stands above the plane. What lies below
    // gets no more than its share, or the weave would show as a net.
    let mut met = [0.0_f64; LANES * SECTIONS];
    fills.clear();
    let carries = load.lifted.iter().any(|&paint| paint > 0.0);
    for ((cell, &even), height) in footprint.cells.iter().zip(&*evens).zip(&*heights) {
        let fill = match height {
            Some(height) if carries => {
                even * uneven((height - plane) / press.hiding_thickness).min(1.0)
            }
            _ => even,
        };
        met[cell.section * LANES + cell.bundle] += fill;
        fills.push(fill);
    }
    // The hairs let go of paint lifted before this press, never in the same
    // place.
    given.clear();
    let held = load.lifted.chunks_mut(pigments.max(1));
    for ((held, lane), area) in held.zip(met).zip(bundles.area.iter().cycle()) {
        // One that barely touches does not pour everything into a cell or two.
        let over = lane.max(0.5 * area * footprint.total / SECTIONS as f64);
        // Dry hairs keep what they lift until they have soaked up enough.
        let (carried, soaks) = (
            held.iter().sum::<f64>(),
            press.soaks * area / SECTIONS as f64,
        );
        let let_go = press.let_go * carried / (carried + soaks).max(f64::MIN_POSITIVE);
        given.extend(held.iter_mut().map(|paint| {
            // Hairs that touch nothing keep their paint.
            if lane <= 0.0 {
                return 0.0;
            }
            let gone = *paint * let_go;
            *paint -= gone * (lane / over);
            (gone / over / cell_area) as f32
        }));
    }
    let shared = evens.iter().zip(&*shares).zip(&*fills).zip(&*heights);
    for (cell, (((&even, &share), &fill), &height)) in footprint.cells.iter().zip(shared) {
        let lane = cell.bundle;
        let Some(index) = on_canvas(cell.column, cell.row) else {
            continue;
        };
        if share <= 0.0 {
            continue;
        }
        let (beside, part) = cell.beside;
        let own = laid[lane] * (1.0 - part) + laid[beside] * part;
        let lane = cell.section * LANES + lane;
        let lane = lane * pigments..(lane + 1) * pigments;
        let held = &mut load.lifted[lane.clone()];
        let mut take = |pigment: usize, thickness: f32| {
            held[pigment] += f64::from(thickness) * cell_area;
        };
        if press.stirs > 0.0 {
            let share = 1.0 - (-press.stirs * even).exp();
            canvas.stir(index, share as f32, press.now, &mut take);
        } else {
            let most = (press.lift * even) as f32;
            canvas.lift(index, most, loaded, press.now, &mut take);
        }
        // Little is pushed until it stands well above the rest, so that the hairs
        // pass over each other's grooves.
        let plane = plane - BLOCKED * sunk * bites(cell.bundle);
        let high = height.map_or(0.0, |height| height - plane);
        if press.pushes > 0.0 && high > 0.0 {
            let most = high * high / (high + press.hiding_thickness);
            let most = most * (1.0 - (-press.pushes * even).exp());
            let gathered = &mut load.pushed[cell.bundle * pigments..][..pigments];
            canvas.scrape(
                index,
                most as f32,
                left as f32,
                press.now,
                |pigment, thickness| {
                    gathered[pigment] += f64::from(thickness) * cell_area;
                },
            );
        }
        // Between two plates a paste comes to rest once its pull on them holds the
        // pressure. What a dab squeezes out is partly its own paint and partly what was
        // here, by how much there is of each.
        let new = own * share;
        let mut squeeze = |canvas: &mut Canvas, fresh: bool| {
            if press.drags || pigments == 0 {
                return;
            }
            let (wet, stiff) = canvas.can_move(index, press.now);
            let wet = f64::from(wet);
            let (whole, part) = if fresh {
                (wet, new.min(wet))
            } else {
                (wet + new, wet)
            };
            let most = (whole - press.holds * f64::from(stiff)) * SQUEEZED * even.min(1.0);
            if most <= 0.0 || part <= 0.0 {
                return;
            }
            let most = (most * part / whole) as f32;
            let gathered = &mut load.pushed[cell.bundle * pigments..][..pigments];
            canvas.drain(index, most, press.now, |pigment, thickness| {
                gathered[pigment] += f64::from(thickness) * cell_area;
            });
        };
        squeeze(canvas, false);
        for (pigment, &thickness) in given[lane].iter().enumerate() {
            if thickness > 0.0 {
                canvas.lay(index, pigment, thickness * fill as f32);
                canvas.note_even(index, thickness * even as f32);
            }
        }
        for &(pigment, part) in &load.pigments {
            canvas.lay(index, pigment, (own * share * part) as f32);
        }
        squeeze(canvas, true);
        canvas.note_even(index, (own * even) as f32);
    }
    // The heap ahead is highest in the middle, so some slides off to the sides, more of it
    // the nearer it is to them.
    if press.drags && pigments > 0 && press.spills > 0.0 {
        let count = bundles.order.len() as f64;
        let much = footprint
            .rims
            .each_ref()
            .map(|rim| rim.iter().map(|r| r.2).sum::<f64>());
        spilled.clear();
        spilled.resize(2 * pigments, 0.0);
        for (rank, &lane) in bundles.order.iter().enumerate() {
            let out = 2.0 * (rank as f64 + 0.5) / count - 1.0;
            let near = (-(1.0 - out.abs()) * press.half_width / SLIDES).exp();
            let side = usize::from(out > 0.0) * pigments;
            let heap = &mut load.pushed[lane * pigments..][..pigments];
            for (volume, spilled) in heap.iter_mut().zip(&mut spilled[side..]) {
                let gone = *volume * press.spills * much[usize::from(out > 0.0)] * near;
                *volume -= gone;
                *spilled += gone;
            }
        }
        for ((spilled, rim), much) in spilled.chunks(pigments).zip(&footprint.rims).zip(much) {
            if spilled.iter().all(|&volume| volume <= 0.0) {
                continue;
            }
            for &(column, row, part) in rim {
                let Some(index) = on_canvas(column, row) else {
                    continue;
                };
                canvas.open(index, mark, press.now, opens);
                for (pigment, volume) in spilled.iter().enumerate().filter(|(_, v)| **v > 0.0) {
                    canvas.lay(index, pigment, (volume * part / much / cell_area) as f32);
                }
            }
        }
    }
    if !press.drags {
        rim(canvas, mark, load, press, &footprint.ring, opens);
        return;
    }
    // What was pushed gathers under the front of the tool, where the hairs meet it
    // again.
    let gathers = |cell: &Cell, even: f64| even * cell.forward.max(0.0).powi(3);
    let mut ahead = [0.0_f64; LANES];
    // Share of it that each bundle has laid.
    let mut laid = [0.0_f64; LANES];
    for (cell, &even) in footprint.cells.iter().zip(&*evens) {
        ahead[cell.bundle] += gathers(cell, even);
    }
    // A bundle that barely touches there keeps some of it for the next press.
    for (ahead, area) in ahead.iter_mut().zip(bundles.area) {
        *ahead = ahead.max(0.02 * area * footprint.total);
    }
    for (cell, &even) in footprint.cells.iter().zip(&*evens) {
        let part = gathers(cell, even) / ahead[cell.bundle].max(f64::MIN_POSITIVE);
        if part <= 0.0 {
            continue;
        }
        laid[cell.bundle] += part;
        let Some(index) = on_canvas(cell.column, cell.row) else {
            continue;
        };
        let gathered = &load.pushed[cell.bundle * pigments..][..pigments];
        for (pigment, volume) in gathered.iter().enumerate().filter(|(_, v)| **v > 0.0) {
            canvas.lay(index, pigment, (volume * part / cell_area) as f32);
        }
    }
    for (gathered, laid) in load.pushed.chunks_mut(pigments.max(1)).zip(laid) {
        gathered
            .iter_mut()
            .for_each(|volume| *volume *= (1.0 - laid).max(0.0));
    }
    if pigments == 0 {
        return;
    }
    // Last, the hairs cut their furrows and heap the paint beside them.
    for cell in footprint.cells.iter().filter(|cell| cell.furrow > 0.0) {
        let Some(index) = on_canvas(cell.column, cell.row) else {
            continue;
        };
        let (wet, stiff) = canvas.can_move(index, press.now);
        let above = f64::from(wet) - press.rides * f64::from(stiff);
        let most = above * cell.furrow * press.cuts * bites(cell.bundle);
        if most <= 0.0 {
            continue;
        }
        cut.clear();
        canvas.drain(index, most as f32, press.now, |pigment, thickness| {
            cut.push((pigment, thickness));
        });
        for (column, row, part) in around(cell.heaped, canvas.cell) {
            let Some(beside) = on_canvas(column, row).filter(|_| part > 0.0) else {
                continue;
            };
            canvas.open(beside, mark, press.now, opens);
            for &(pigment, thickness) in &*cut {
                canvas.lay(beside, pigment, thickness * part as f32);
            }
        }
    }
}

/// Lays what a tool that is only set down squeezed out, in a rim around it.
fn rim(
    canvas: &mut Canvas,
    mark: u32,
    load: &mut Load,
    press: &Press,
    ring: &[(i64, i64, f64)],
    opens: Opens,
) {
    let pigments = canvas.pigments();
    let mut out = vec![0.0_f64; pigments];
    for gathered in load.pushed.chunks_mut(pigments.max(1)) {
        for (out, volume) in out.iter_mut().zip(gathered) {
            *out += std::mem::take(volume);
        }
    }
    let (columns, rows) = (canvas.columns as i64, canvas.rows as i64);
    let cell_area = canvas.cell * canvas.cell;
    for &(x, y, part) in ring {
        if x < 0 || y < 0 || x >= columns || y >= rows {
            continue;
        }
        let index = (y * columns + x) as usize;
        canvas.open(index, mark, press.now, opens);
        for (pigment, volume) in out.iter().enumerate().filter(|(_, v)| **v > 0.0) {
            canvas.lay(index, pigment, (volume * part / cell_area) as f32);
        }
    }
}
