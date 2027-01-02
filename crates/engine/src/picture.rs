//! A finished picture, and the parts and sizes of it a viewer may ask for.

use crate::optics::{linear_to_srgb, srgb_to_linear};

/// Pixels in sRGB with alpha, row by row.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Part of a picture, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
}

impl Area {
    /// The cells covering a part of the canvas given in meters, cut off at the
    /// canvas's edges. None if it lies outside.
    pub fn covering(
        [left, top, width, height]: [f64; 4],
        cell: f64,
        (columns, rows): (usize, usize),
    ) -> Option<Self> {
        let span = |from: f64, length: f64, cells: usize| {
            let first = (from / cell).floor().clamp(0.0, cells as f64) as u32;
            let last = ((from + length) / cell).ceil().clamp(0.0, cells as f64) as u32;
            (last > first).then(|| (first, last - first))
        };
        let (left, width) = span(left, width, columns)?;
        let (top, height) = span(top, height, rows)?;
        Some(Self {
            left,
            top,
            width,
            height,
        })
    }
}

impl Picture {
    /// The same view for every medium. Crop before shrinking, so a detail
    /// gets the full resolution of the requested size.
    pub fn view(self, area: Option<Area>, longest: Option<u32>) -> Self {
        let part = match area {
            Some(area) => self.crop(area),
            None => self,
        };
        match longest {
            Some(longest) => part.fit(longest),
            None => part,
        }
    }

    /// Cuts out a part, which must lie within the picture.
    pub fn crop(&self, area: Area) -> Self {
        let stride = self.width as usize * 4;
        let (left, width) = (area.left as usize * 4, area.width as usize * 4);
        let rgba = self
            .rgba
            .chunks_exact(stride)
            .skip(area.top as usize)
            .take(area.height as usize)
            .flat_map(|row| &row[left..left + width])
            .copied()
            .collect();
        Self {
            width: area.width,
            height: area.height,
            rgba,
        }
    }

    /// Shrinks the picture so neither side is longer than `longest`, averaging
    /// light and not sRGB values. Never enlarges.
    pub fn fit(self, longest: u32) -> Self {
        let scale = f64::from(longest) / f64::from(self.width.max(self.height));
        if scale >= 1.0 {
            return self;
        }
        let side = |v: u32| ((f64::from(v) * scale).round() as u32).max(1);
        let (width, height) = (side(self.width), side(self.height));
        let linear: [f32; 256] = std::array::from_fn(|v| srgb_to_linear(v as f32 / 255.0));
        let (across, down) = (shares(self.width, width), shares(self.height, height));

        // Shrink each row, then blend the shrunk rows.
        let rows: Vec<Vec<[f32; 3]>> = self
            .rgba
            .chunks_exact(self.width as usize * 4)
            .map(|row| {
                across
                    .iter()
                    .map(|(first, shares)| {
                        sum(shares
                            .iter()
                            .zip(row.as_chunks::<4>().0[*first..].iter())
                            .map(|(&share, p)| {
                                (share, [p[0], p[1], p[2]].map(|v| linear[usize::from(v)]))
                            }))
                    })
                    .collect()
            })
            .collect();
        let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
        for (first, shares) in &down {
            for column in 0..width as usize {
                let color = sum(shares
                    .iter()
                    .zip(&rows[*first..])
                    .map(|(&share, row)| (share, row[column])));
                rgba.extend(color.map(|v| (linear_to_srgb(v) * 255.0).round() as u8));
                rgba.push(255);
            }
        }
        Self {
            width,
            height,
            rgba,
        }
    }
}

impl Picture {
    /// Without color: each pixel as the gray that is as light.
    pub fn grays(mut self) -> Self {
        for pixel in self.rgba.as_chunks_mut::<4>().0 {
            let [r, g, b] = [pixel[0], pixel[1], pixel[2]].map(linear);
            let gray = to_byte(0.2126 * r + 0.7152 * g + 0.0722 * b);
            pixel[..3].fill(gray);
        }
        self
    }

    /// Blurred as by eyes nearly shut, averaging light. `radius` is in pixels.
    pub fn blurred(self, radius: usize) -> Self {
        let (width, height) = (self.width as usize, self.height as usize);
        let pixels = self.rgba.as_chunks::<4>().0.iter();
        let mut light: Vec<[f32; 3]> = pixels.map(|p| [p[0], p[1], p[2]].map(linear)).collect();
        // Three averages in a row come close to a smooth blur. Turning the
        // picture on its side each time does rows and columns alike.
        for _ in 0..3 {
            light = averaged(&light, width, radius);
            light = averaged(&light, height, radius);
        }
        let bytes = light.iter().flat_map(|&[r, g, b]| {
            let [r, g, b] = [r, g, b].map(to_byte);
            [r, g, b, 255]
        });
        Self {
            rgba: bytes.collect(),
            ..self
        }
    }
}

fn linear(v: u8) -> f32 {
    srgb_to_linear(f32::from(v) / 255.0)
}

fn to_byte(v: f32) -> u8 {
    (linear_to_srgb(v) * 255.0).round() as u8
}

/// Averages each pixel of a row with those up to `radius` away, as far as the
/// row goes, and returns the picture with rows and columns exchanged.
fn averaged(light: &[[f32; 3]], width: usize, radius: usize) -> Vec<[f32; 3]> {
    let height = light.len() / width;
    let mut turned = vec![[0.0; 3]; light.len()];
    for (y, row) in light.chunks_exact(width).enumerate() {
        // Sums up to each pixel, so that any stretch is one subtraction.
        let mut sums = vec![[0.0_f64; 3]];
        for (x, pixel) in row.iter().enumerate() {
            let last = sums[x];
            sums.push(std::array::from_fn(|band| {
                last[band] + f64::from(pixel[band])
            }));
        }
        for x in 0..width {
            let (from, to) = (x.saturating_sub(radius), (x + radius + 1).min(width));
            turned[x * height + y] = std::array::from_fn(|band| {
                ((sums[to][band] - sums[from][band]) / (to - from) as f64) as f32
            });
        }
    }
    turned
}

fn sum(parts: impl Iterator<Item = (f32, [f32; 3])>) -> [f32; 3] {
    parts.fold([0.0; 3], |total, (share, color)| {
        std::array::from_fn(|band| total[band] + share * color[band])
    })
}

/// For each of `to` pixels, the first of `from` pixels it covers and the share
/// it takes from that one and those after it.
fn shares(from: u32, to: u32) -> Vec<(usize, Vec<f32>)> {
    let size = f64::from(from) / f64::from(to);
    (0..to)
        .map(|index| {
            let start = f64::from(index) * size;
            let end = (start + size).min(f64::from(from));
            let (first, last) = (start.floor() as u32, end.ceil() as u32);
            let shares = (first..last)
                .map(|pixel| {
                    let covered = end.min(f64::from(pixel + 1)) - start.max(f64::from(pixel));
                    (covered.max(0.0) / size) as f32
                })
                .collect();
            (first as usize, shares)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gray(width: u32, values: &[u8]) -> Picture {
        Picture {
            width,
            height: values.len() as u32 / width,
            rgba: values.iter().flat_map(|&v| [v, v, v, 255]).collect(),
        }
    }

    #[test]
    fn grays_keep_how_light_a_color_is() {
        let pixel = |color: [u8; 3]| Picture {
            width: 1,
            height: 1,
            rgba: [&color[..], &[255]].concat(),
        };
        let gray = |color| pixel(color).grays().rgba;
        assert_eq!(gray([255; 3]), [255; 4]);
        assert_eq!(gray([90; 3]), [90, 90, 90, 255]);
        // Yellow is light and blue dark, though both are strong.
        assert!(gray([255, 220, 0])[0] > 200 && gray([0, 0, 255])[0] < 80);
    }

    #[test]
    fn a_blur_spreads_evenly_and_leaves_a_plain_picture_alone() {
        let plain = gray(7, &[120; 35]);
        assert_eq!(plain.clone().blurred(2), plain);

        let mut dot = vec![0; 99 * 51];
        dot[25 * 99 + 49] = 255;
        let blurred = gray(99, &dot).blurred(3);
        let at = |x: usize, y: usize| blurred.rgba[4 * (y * 99 + x)];
        assert!(at(49, 25) < 60 && at(49, 25) > 0);
        assert_eq!([at(45, 25), at(49, 21)], [at(53, 25), at(49, 29)]);
        assert_eq!(at(45, 25), at(49, 21));
        assert_eq!(at(60, 25), 0);
    }

    #[test]
    fn crops_by_meters_and_stays_inside() {
        let picture = gray(3, &[1, 2, 3, 4, 5, 6]);
        let area = |meters| Area::covering(meters, 0.1, (3, 2));
        assert_eq!(
            picture.crop(area([0.15, 0.1, 9.0, 9.0]).unwrap()),
            gray(2, &[5, 6])
        );
        assert_eq!(area([0.5, 0.0, 0.1, 0.1]), None);
    }

    #[test]
    fn shrinking_averages_light() {
        // Half black and half white is half the light, which is 188 in sRGB.
        let shrunk = gray(4, &[0, 255, 255, 255, 255, 0, 255, 255]).fit(2);
        assert_eq!(shrunk, gray(2, &[188, 255]));
        let uneven = gray(5, &[77; 15]).fit(3);
        assert_eq!(uneven, gray(3, &[77; 6]));
        let small = gray(2, &[1, 2]);
        assert_eq!(small.clone().fit(10), small);
    }
}
