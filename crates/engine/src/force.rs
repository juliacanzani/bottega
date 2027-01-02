//! Force: what passes between the tool and the canvas.
//!
//! Crude on purpose. Paint leaves the brush, more of it into valleys than onto
//! ridges. The hairs lift wet paint from beneath, carry it along in bundles and
//! lay it down again. Wet paint that stands higher than the plane they press on they
//! push along ahead of them.

use std::ops::Range;

use crate::bundle::Bundles;
use crate::canvas::{Canvas, Opens, Rows};
use crate::contact::{Cell, Footprint, LANES, SECTIONS, around, each};
use crate::noise::{ease, smooth};

/// Most that a valley raises a cell's share of the paint, and a ridge lowers
/// it, as a factor. By eye.
const MOST_UNEVEN: f64 = 4.0;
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
/// Share of the paint a tool could squeeze out that does not rise between the hairs
/// instead. By eye.
const SQUEEZED: f64 = 0.6;
/// What paint bears on top of its yield stress because it flows, in pascals: as much as 0.3
/// pascal seconds does in a layer of 0.1 mm beneath a hand that moves 10 cm a second. A guess.
const FLOWING: f64 = 300.0;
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
    /// Volume with less than which the tool's hairs skip the valleys, in cubic meters.
    pub dries: f64,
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
    /// Part of its way over a place that it covers in this press, as far as it can squeeze
    /// paint out to its sides.
    pub squeezes: f64,
    /// The places along the mark that lie behind its first press and ahead of its last, in
    /// meters. What is squeezed out there goes around the ends.
    pub caps: [Range<f64>; 2],
    /// Share of what is squeezed out to the sides that goes on around the ends, as it does
    /// for a mark that hardly moves.
    pub rounds: f64,
    /// Whether it lifts after this press.
    pub last: bool,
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
    /// What each cell gets, strip by strip.
    parts: Vec<Vec<Part>>,
    /// What the hairs let go of over a cell of whole share, in meters of each
    /// pigment, in the order of the paint they lifted.
    given: Vec<f32>,
    /// What spills at either side, by pigment, in cubic meters.
    spilled: Vec<f64>,
    /// What is squeezed out, by pigment, in cubic meters: to the left and right, and over
    /// the whole mark behind its first press and ahead of its last.
    squeezed: Vec<f64>,
}

/// What a cell gets of the paint.
struct Part {
    /// Its share on a level canvas.
    even: f64,
    /// Its share on this one, more in valleys and less on ridges.
    share: f64,
    /// Its share of what the hairs carry.
    fill: f64,
    /// How high it stands, in meters, if it is on the canvas.
    height: Option<f64>,
}

fn add(all: &mut [f64], more: &[f64]) {
    all.iter_mut()
        .zip(more)
        .for_each(|(all, more)| *all += more);
}

/// The canvas beneath each strip of the contact.
fn beneath<'a>(canvas: &'a mut Canvas, footprint: &Footprint) -> Vec<Rows<'a>> {
    let mut rest = canvas.whole();
    let mut rows = Vec::with_capacity(footprint.strips.len());
    for next in footprint.strips.iter().skip(1) {
        let (above, below) = rest.split(next.from);
        rows.push(above);
        rest = below;
    }
    rows.push(rest);
    rows
}

/// What a cell's height makes of its share of the paint, by how many times the paint
/// that hides relief it stands above the rest.
fn uneven(high: f64) -> f64 {
    (-high).exp().clamp(1.0 / MOST_UNEVEN, MOST_UNEVEN)
}

/// Share of a cell that hairs reach: all of it where they touch firmly, and only
/// what stands high where they barely do.
pub(crate) fn grip(touch: f64, high: f64) -> f64 {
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
        parts,
        given,
        spilled,
        squeezed,
    }: &mut Scratch,
) {
    if footprint.total <= 0.0 {
        return;
    }
    // How much goes to either side here.
    let much = footprint
        .rims
        .each_ref()
        .map(|rim| rim.iter().map(|r| r.2).sum::<f64>());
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
        let whole = press.dries * bundles.area[lane];
        if loaded && whole > 0.0 {
            (load.volume[lane] / whole).min(1.0)
        } else {
            1.0
        }
    });
    parts.resize_with(footprint.strips.len(), Vec::new);
    let strips = beneath(canvas, footprint).into_iter();
    let strips = strips.zip(&footprint.strips).zip(&mut *parts).collect();
    let found = each(strips, |((mut rows, strip), parts)| {
        let mut lanes = [0.0_f64; LANES];
        let (mut piled, mut touched) = (0.0, 0.0);
        parts.clear();
        parts.extend(strip.cells.iter().map(|cell| {
            let full = cell.share * cell.touch;
            let Some(index) = rows.at(cell.column, cell.row) else {
                lanes[cell.bundle] += full;
                return Part {
                    even: full,
                    share: full,
                    fill: 0.0,
                    height: None,
                };
            };
            rows.open(index, mark, press.now, opens);
            let standing = f64::from(rows.standing(index));
            let height = f64::from(rows.around(index)) + standing;
            piled += full * height;
            touched += full;
            let touch = cell.touch * wet[cell.bundle];
            let chance = if touch < 1.0 {
                let (along, across) = cell.place;
                PATCHY * (smooth(u64::from(mark), across / STREAK.1, along / STREAK.0) - 0.5)
            } else {
                0.0
            };
            let even = cell.share * grip(touch, standing / GRAIN + chance);
            lanes[cell.bundle] += even;
            Part {
                even,
                share: even * uneven(standing / press.hiding_thickness),
                fill: 0.0,
                height: Some(height),
            }
        }));
        // Stiff paint holds the hairs up. Soft paint lets them down toward the ground.
        let (mut deep, mut bears, mut asked) = (0.0, 0.0, 0.0);
        for cell in strip.cells.iter().step_by(ASKED) {
            if let Some(index) = rows.at(cell.column, cell.row) {
                let (wet, stiff) = rows.can_move(index, press.now);
                deep += f64::from(wet);
                bears += f64::from(wet * stiff);
                asked += 1.0;
            }
        }
        let whole = parts.iter().map(|part| part.share).sum::<f64>();
        (lanes, [piled, touched, deep, bears, asked, whole])
    });
    let mut lanes = [0.0_f64; LANES];
    let mut sums = [0.0; 6];
    for (strip, sum) in found {
        add(&mut lanes, &strip);
        add(&mut sums, &sum);
    }
    let [piled, touched, deep, bears, asked, whole] = sums;
    let left = press.rides * bears / deep.max(f64::MIN_POSITIVE);
    let sunk = (deep / f64::max(asked, 1.0) - left).max(0.0);
    // The plane they press on: the mean height beneath them.
    let plane = piled / touched.max(f64::MIN_POSITIVE);
    // Hairs full of paint of their own ride on it.
    let bites = |lane: usize| {
        if loaded { 1.0 - wet[lane] } else { 1.0 }
    };
    let cell_area = canvas.cell * canvas.cell;
    // Valleys and ridges only move paint about.
    let level = lanes.iter().sum::<f64>() / whole.max(f64::MIN_POSITIVE);
    // What was pushed gathers under the front of the tool, where the hairs meet it again.
    let gathers = |cell: &Cell, even: f64| even * cell.forward.max(0.0).powi(3);
    // What they carry hardly stays on what stands above the plane. What lies below
    // gets no more than its share, or the weave would show as a net.
    let carries = load.lifted.iter().any(|&paint| paint > 0.0);
    let strips = footprint.strips.iter().zip(&mut *parts).collect();
    let reached = each(strips, |(strip, parts)| {
        let (mut taken, mut ahead) = ([0.0_f64; LANES], [0.0_f64; LANES]);
        let mut met = [0.0_f64; LANES * SECTIONS];
        for (cell, part) in strip.cells.iter().zip(parts) {
            part.share *= level;
            let (beside, its) = cell.beside;
            taken[cell.bundle] += part.share * (1.0 - its);
            taken[beside] += part.share * its;
            ahead[cell.bundle] += gathers(cell, part.even);
            part.fill = match part.height {
                Some(height) if carries => {
                    part.even * uneven((height - plane) / press.hiding_thickness).min(1.0)
                }
                _ => part.even,
            };
            met[cell.section * LANES + cell.bundle] += part.fill;
        }
        (taken, ahead, met)
    });
    let (mut taken, mut ahead) = ([0.0_f64; LANES], [0.0_f64; LANES]);
    let mut met = [0.0_f64; LANES * SECTIONS];
    for strip in reached {
        add(&mut taken, &strip.0);
        add(&mut ahead, &strip.1);
        add(&mut met, &strip.2);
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
    let own_paint = &load.pigments;
    let trade = |rows: &mut Rows,
                 cells: &[Cell],
                 parts: &[Part],
                 lifted: &mut [f64],
                 pushed: &mut [f64],
                 squeezed: &mut [f64]| {
        for (cell, part) in cells.iter().zip(parts) {
            let &Part {
                even,
                share,
                fill,
                height,
            } = part;
            let lane = cell.bundle;
            let Some(index) = rows.at(cell.column, cell.row) else {
                continue;
            };
            if share <= 0.0 {
                continue;
            }
            let (beside, part) = cell.beside;
            let own = laid[lane] * (1.0 - part) + laid[beside] * part;
            let lane = cell.section * LANES + lane;
            let lane = lane * pigments..(lane + 1) * pigments;
            let held = &mut lifted[lane.clone()];
            let mut take = |pigment: usize, thickness: f32| {
                held[pigment] += f64::from(thickness) * cell_area;
            };
            if press.stirs > 0.0 {
                let share = 1.0 - (-press.stirs * even).exp();
                rows.stir(index, share as f32, press.now, &mut take);
            } else {
                let most = (press.lift * even) as f32;
                rows.lift(index, most, loaded, press.now, &mut take);
            }
            // Little is pushed until it stands well above the rest, so that the hairs
            // pass over each other's grooves.
            let plane = plane - BLOCKED * sunk * bites(cell.bundle);
            let high = height.map_or(0.0, |height| height - plane);
            if press.pushes > 0.0 && high > 0.0 {
                let most = high * high / (high + press.hiding_thickness);
                let most = most * (1.0 - (-press.pushes * even).exp());
                let gathered = &mut pushed[cell.bundle * pigments..][..pigments];
                rows.scrape(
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
            let mut squeeze = |rows: &mut Rows, fresh: bool| {
                if press.drags || pigments == 0 {
                    return;
                }
                let (wet, stiff) = rows.can_move(index, press.now);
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
                let gathered = &mut pushed[cell.bundle * pigments..][..pigments];
                rows.drain(index, most, press.now, |pigment, thickness| {
                    gathered[pigment] += f64::from(thickness) * cell_area;
                });
            };
            squeeze(rows, false);
            for (pigment, &thickness) in given[lane].iter().enumerate() {
                if thickness > 0.0 {
                    rows.lay(index, pigment, thickness * fill as f32);
                    rows.note_even(index, thickness * even as f32);
                }
            }
            for &(pigment, part) in own_paint {
                rows.lay(index, pigment, (own * share * part) as f32);
            }
            squeeze(rows, true);
            rows.note_even(index, (own * even) as f32);
            // The same under a brush that moves on, if it is full enough to ride on its
            // paint. Most of what goes ahead or behind it meets again.
            let (along, aside) = cell.place;
            let sideways = |aside: f64| cell.sideways * much[usize::from(aside > 0.0)];
            let (way, part) = match press.caps.iter().position(|cap| cap.contains(&along)) {
                Some(end) => {
                    // More the farther out, or the first and last press would show.
                    let cap = &press.caps[end];
                    let inward = if end == 0 {
                        cap.end - along
                    } else {
                        along - cap.start
                    };
                    let out = ease((inward / (cap.end - cap.start)).clamp(0.0, 1.0));
                    let aside = sideways(aside);
                    (2 + end, aside + (1.0 - aside) * out)
                }
                None => (usize::from(aside > 0.0), sideways(aside)),
            };
            let part = part * press.squeezes * wet[cell.bundle] * even.min(1.0);
            if press.drags && part > 0.0 {
                let (wet, stiff) = rows.can_move(index, press.now);
                let (wet, stiff) = (f64::from(wet), f64::from(stiff));
                // The drag already shears the paint, so the least pressure moves it aside
                // as well. It goes aside by as much of the way as the pull to the side is
                // of the whole pull. A round contact so loses a quarter of its thickness
                // over what would stay beneath it at rest.
                let aside = wet / (4.0 * press.holds * (stiff + FLOWING));
                let most = wet * SQUEEZED * (1.0 - (-2.0 * aside * part).exp());
                if most > 0.0 {
                    let gathered = &mut squeezed[way * pigments..][..pigments];
                    rows.drain(index, most as f32, press.now, |pigment, thickness| {
                        gathered[pigment] += f64::from(thickness) * cell_area;
                    });
                }
            }
        }
    };
    squeezed.resize(4 * pigments, 0.0);
    let strips = beneath(canvas, footprint).into_iter();
    let mut strips: Vec<_> = strips.zip(&footprint.strips).zip(&*parts).collect();
    if let [((rows, strip), parts)] = &mut strips[..] {
        trade(
            rows,
            &strip.cells,
            parts,
            &mut load.lifted,
            &mut load.pushed,
            squeezed,
        );
    } else {
        let size = (load.lifted.len(), load.pushed.len());
        let taken = each(strips, |((mut rows, strip), parts)| {
            let (mut lifted, mut pushed) = (vec![0.0; size.0], vec![0.0; size.1]);
            let mut squeezed = vec![0.0; 4 * pigments];
            trade(
                &mut rows,
                &strip.cells,
                parts,
                &mut lifted,
                &mut pushed,
                &mut squeezed,
            );
            (lifted, pushed, squeezed)
        });
        for (lifted, pushed, out) in taken {
            add(&mut load.lifted, &lifted);
            add(&mut load.pushed, &pushed);
            add(squeezed, &out);
        }
    }
    // The heap ahead is highest in the middle, so some slides off to the sides, more of it
    // the nearer it is to them.
    if press.drags && pigments > 0 && press.spills > 0.0 {
        let count = bundles.order.len() as f64;
        let (sides, ends) = squeezed.split_at_mut(2 * pigments);
        for (index, volume) in sides.iter_mut().enumerate() {
            let around = press.rounds * *volume;
            *volume -= around;
            for end in ends.iter_mut().skip(index % pigments).step_by(pigments) {
                *end += 0.5 * around;
            }
        }
        spilled.clear();
        spilled.extend_from_slice(sides);
        sides.fill(0.0);
        let spills = press.spills * footprint.heaped;
        for (rank, &lane) in bundles.order.iter().enumerate() {
            let out = 2.0 * (rank as f64 + 0.5) / count - 1.0;
            let near = (-(1.0 - out.abs()) * press.half_width / SLIDES).exp();
            let side = usize::from(out > 0.0) * pigments;
            let heap = &mut load.pushed[lane * pigments..][..pigments];
            for (volume, spilled) in heap.iter_mut().zip(&mut spilled[side..]) {
                let gone = *volume * spills * much[usize::from(out > 0.0)] * near;
                *volume -= gone;
                *spilled += gone;
            }
        }
        let mut rows = canvas.whole();
        for ((spilled, rim), much) in spilled.chunks(pigments).zip(&footprint.rims).zip(much) {
            if spilled.iter().all(|&volume| volume <= 0.0) {
                continue;
            }
            for &(column, row, part) in rim {
                let Some(index) = rows.at(column, row) else {
                    continue;
                };
                rows.open(index, mark, press.now, opens);
                for (pigment, volume) in spilled.iter().enumerate().filter(|(_, v)| **v > 0.0) {
                    rows.lay(index, pigment, (volume * part / much / cell_area) as f32);
                }
            }
        }
    }
    if !press.drags {
        let mut out = vec![0.0_f64; pigments];
        for gathered in load.pushed.chunks_mut(pigments.max(1)) {
            add(&mut out, gathered);
            gathered.fill(0.0);
        }
        rim(canvas, mark, &out, press, &footprint.rings[0], opens);
        return;
    }
    if press.last && pigments > 0 {
        let ends = squeezed[2 * pigments..].chunks(pigments);
        for (out, ring) in ends.zip(&footprint.rings) {
            rim(canvas, mark, out, press, ring, opens);
        }
    }
    // A bundle that barely touches the heap keeps some of it for the next press.
    for (ahead, area) in ahead.iter_mut().zip(bundles.area) {
        *ahead = ahead.max(0.02 * area * footprint.total);
    }
    let pushed = &load.pushed;
    let cell = canvas.cell;
    let strips = beneath(canvas, footprint).into_iter();
    let strips = strips.zip(&footprint.strips).zip(&*parts).collect();
    let left = each(strips, |((mut rows, strip), parts)| {
        // Share of the heap that each bundle has laid.
        let mut laid = [0.0_f64; LANES];
        for (cell, part) in strip.cells.iter().zip(parts) {
            let part = gathers(cell, part.even) / ahead[cell.bundle].max(f64::MIN_POSITIVE);
            if part <= 0.0 {
                continue;
            }
            laid[cell.bundle] += part;
            let Some(index) = rows.at(cell.column, cell.row) else {
                continue;
            };
            let gathered = &pushed[cell.bundle * pigments..][..pigments];
            for (pigment, volume) in gathered.iter().enumerate().filter(|(_, v)| **v > 0.0) {
                rows.lay(index, pigment, (volume * part / cell_area) as f32);
            }
        }
        // Last, the hairs cut their furrows and heap the paint beside them. What lands
        // on another strip waits.
        let mut waits = Vec::new();
        let mut cut: Vec<(usize, f32)> = Vec::new();
        for hairs in strip.cells.iter().filter(|cell| cell.furrow > 0.0) {
            let Some(index) = rows.at(hairs.column, hairs.row) else {
                continue;
            };
            let bites = bites(hairs.bundle);
            if bites <= 0.0 {
                continue;
            }
            let (wet, stiff) = rows.can_move(index, press.now);
            let above = f64::from(wet) - press.rides * f64::from(stiff);
            let most = above * hairs.furrow * press.cuts * bites;
            if most <= 0.0 {
                continue;
            }
            cut.clear();
            rows.drain(index, most as f32, press.now, |pigment, thickness| {
                cut.push((pigment, thickness));
            });
            for (column, row, part) in around(hairs.heaped, cell) {
                if part <= 0.0 {
                    continue;
                }
                if let Some(beside) = rows.at(column, row) {
                    rows.open(beside, mark, press.now, opens);
                    for &(pigment, thickness) in &cut {
                        rows.lay(beside, pigment, thickness * part as f32);
                    }
                } else {
                    let paint = cut.iter().map(|&(pigment, thickness)| {
                        (column, row, pigment, thickness * part as f32)
                    });
                    waits.extend(paint);
                }
            }
        }
        (laid, waits)
    });
    let mut laid = [0.0_f64; LANES];
    let mut rows = canvas.whole();
    for (strip, waits) in left {
        add(&mut laid, &strip);
        for (column, row, pigment, thickness) in waits {
            if let Some(index) = rows.at(column, row) {
                rows.open(index, mark, press.now, opens);
                rows.lay(index, pigment, thickness);
            }
        }
    }
    for (gathered, laid) in load.pushed.chunks_mut(pigments.max(1)).zip(laid) {
        gathered
            .iter_mut()
            .for_each(|volume| *volume *= (1.0 - laid).max(0.0));
    }
}

/// Lays what a tool squeezed out, by pigment in cubic meters, in a rim around it.
fn rim(
    canvas: &mut Canvas,
    mark: u32,
    out: &[f64],
    press: &Press,
    ring: &[(i64, i64, f64)],
    opens: Opens,
) {
    let cell_area = canvas.cell * canvas.cell;
    let mut rows = canvas.whole();
    for &(column, row, part) in ring {
        let Some(index) = rows.at(column, row) else {
            continue;
        };
        rows.open(index, mark, press.now, opens);
        for (pigment, volume) in out.iter().enumerate().filter(|(_, v)| **v > 0.0) {
            rows.lay(index, pigment, (volume * part / cell_area) as f32);
        }
    }
}
