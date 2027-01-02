//! Free-space propagation from a luminous aperture to a parallel screen.
//! Convolution sums secondary waves from all the slits, including their
//! phase. The FFT makes a dense score cost about as much as one stroke.

use std::f64::consts::TAU;

use rayon::prelude::*;
use rustfft::{Fft, FftPlanner};

use super::{Complex, Grid, Spectrum};
use crate::Diffraction;

pub(super) fn propagate(aperture: &mut [Spectrum], grid: &Grid, medium: &Diffraction) {
    let Grid {
        cols, rows, pitch, ..
    } = *grid;
    let mut planner = FftPlanner::<f32>::new();
    let horizontal = planner.plan_fft_forward(cols);
    let vertical = planner.plan_fft_forward(rows);
    let back_vertical = planner.plan_fft_inverse(rows);
    let back_horizontal = planner.plan_fft_inverse(cols);
    let len = cols * rows;
    let mut field = vec![Complex::ZERO; len];
    let mut signal = vec![Complex::ZERO; len];
    let mut kernel = vec![Complex::ZERO; len];

    // The distance from a source to a pixel only depends on their offset.
    let z = medium.distance;
    let offset = |i: usize, n: usize| (i.min(n - i) as f64 * pitch).powi(2);
    let x2: Vec<_> = (0..cols).map(|x| offset(x, cols)).collect();
    for (band, wavelength) in medium.wavelengths.into_iter().enumerate() {
        field
            .par_iter_mut()
            .zip(&*aperture)
            .for_each(|(f, a)| *f = a[band]);
        transform(&mut field, &mut signal, &*horizontal, &*vertical);

        // A spherical wave travels sqrt(x²+y²+z²). Subtract the common z
        // to set the phase origin at the center of the wave. The window
        // falls smoothly to zero before the edge of the padded grid.
        let k = TAU / wavelength;
        let range2 = medium.reach * medium.reach;
        let norm = 1.0 / len as f64;
        field.par_chunks_mut(cols).enumerate().for_each(|(y, row)| {
            let y2 = offset(y, rows);
            for (v, &x2) in row.iter_mut().zip(&x2) {
                let r2 = x2 + y2;
                *v = if r2 < range2 {
                    let d = (r2 + z * z).sqrt();
                    let fade = (1.0 - r2 / range2).powi(2);
                    let amplitude = norm * fade * z / d;
                    Complex::from_polar(amplitude as f32, (k * (d - z)) as f32)
                } else {
                    Complex::ZERO
                };
            }
        });
        transform(&mut field, &mut kernel, &*horizontal, &*vertical);
        signal
            .par_iter_mut()
            .zip(&kernel)
            .for_each(|(f, h)| *f *= *h);
        // Spectra are transposed. Undo the vertical transform first.
        transform(&mut signal, &mut field, &*back_vertical, &*back_horizontal);
        aperture
            .par_iter_mut()
            .zip(&field)
            .for_each(|(a, f)| a[band] = *f);
    }
}

/// Transform contiguous rows, transpose in small blocks, transform the columns.
/// The output stays transposed until the inverse pass.
fn transform(input: &mut [Complex], output: &mut [Complex], x: &dyn Fft<f32>, y: &dyn Fft<f32>) {
    fn lines(data: &mut [Complex], fft: &dyn Fft<f32>) {
        data.par_chunks_exact_mut(fft.len()).for_each_init(
            || vec![Complex::ZERO; fft.get_inplace_scratch_len()],
            |row_buffer, line| fft.process_with_scratch(line, row_buffer),
        );
    }
    lines(input, x);
    let (cols, rows) = (x.len(), y.len());
    const BLOCK: usize = 16;
    output
        .par_chunks_mut(rows * BLOCK)
        .enumerate()
        .for_each(|(block, columns)| {
            let left = block * BLOCK;
            let width = columns.len() / rows;
            for (j, line) in input.chunks_exact(cols).enumerate() {
                for i in 0..width {
                    columns[i * rows + j] = line[left + i];
                }
            }
        });
    lines(output, y);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_pinholes_match_a_direct_sum_on_a_rectangular_screen() {
        let grid = Grid {
            cols: 45,
            rows: 32,
            pad: 10,
            pitch: 0.001,
        };
        let medium = Diffraction {
            background: "#000000".to_string().try_into().unwrap(),
            wavelengths: [0.006, 0.005, 0.004],
            distance: 0.004,
            reach: 0.0095,
            exposure: 1.0,
            emission: Default::default(),
        };
        let holes = [(18, 14, Complex::ONE), (24, 17, Complex::I)];
        let mut field = vec![[Complex::ZERO; 3]; grid.rows * grid.cols];
        for (x, y, wave) in holes {
            field[y * grid.cols + x] = [wave; 3];
        }
        propagate(&mut field, &grid, &medium);

        // Check amplitude and phase before any display mapping.
        for (i, pixel) in field.iter().enumerate() {
            let (x, y) = (i % grid.cols, i / grid.cols);
            for (&actual, wavelength) in pixel.iter().zip(medium.wavelengths) {
                let mut expected = Complex::ZERO;
                for (u, v, wave) in holes {
                    let r = grid.pitch * (x.abs_diff(u) as f64).hypot(y.abs_diff(v) as f64);
                    let path = r.hypot(medium.distance);
                    let cycles = (path - medium.distance) / wavelength;
                    let window = (1.0 - (r / medium.reach).powi(2)).max(0.0).powi(2);
                    let weight = window * medium.distance / path;
                    expected += wave * Complex::from_polar(weight as f32, (TAU * cycles) as f32);
                }
                assert!((actual - expected).norm() < 1e-5, "at ({x}, {y})");
            }
        }
    }
}
