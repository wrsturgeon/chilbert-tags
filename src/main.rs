//%%%%%%%%%%%%%%%% SETTINGS %%%%%%%%%%%%%%%%//
const N_TAGS: usize = 100;
const LG_IMAGE_SIDE_LENGTH: u8 = 10;
//%%%%%%%%%%%%%%%% SETTINGS %%%%%%%%%%%%%%%%//

use {
    bracket_color::{hsv::HSV, rgb::RGB},
    core::ops::RangeInclusive,
    image::{Rgb, RgbImage},
};

const IMAGE_SIDE_LENGTH: u32 = 1 << LG_IMAGE_SIDE_LENGTH;
const N_PIXELS: usize = 1 << (LG_IMAGE_SIDE_LENGTH << 1);

fn main() {
    // Iterate through tuples of indices sorted by their sum:
    // e.g. (0, 1), (1, 0), (0, 2), (1, 1), (2, 0), (0, 3), ...
    for (tag_index, (color_range, hue_index, saturation_and_value_index)) in
        color_range_and_hsv_indices().take(N_TAGS).enumerate()
    {
        // Hue is independent of saturation and value, but
        // saturation and value are tied s.t.
        // only one of them can be < 1 at any time:
        // color can either be vibrant mixed with black,
        // vibrant mixed with white, or fully vibrant, but
        // never simply dimmed between black and white.

        // Create a new image, then iterate over its pixels:
        let mut im = RgbImage::new(IMAGE_SIDE_LENGTH, IMAGE_SIDE_LENGTH);
        for y in 0..IMAGE_SIDE_LENGTH {
            for x in 0..IMAGE_SIDE_LENGTH {
                // Compute hue and the combined saturation-value axis:
                let (h, sv) = {
                    // Unroll this coordinate to see where it would end up
                    // on the line that snakes through the whole Hilbert curve:
                    let unrolled = hilbert_curve::convert_2d_to_1d(
                        x as usize,
                        y as usize,
                        const { IMAGE_SIDE_LENGTH as usize },
                    );

                    // Make the above coordinate into a fraction of the whole line:
                    #[expect(clippy::cast_precision_loss, reason = "acceptable")]
                    let x = unrolled as f64 * const { 1. / (N_PIXELS as f64) };

                    // Variables to be written later on, but
                    // initialized at the first valid polynomial.
                    // We're skipping the first Chebyshev polynomial,
                    // since it's a constant value of 1,
                    // and if that's saturation/value, then it's just black.
                    let mut h = x;
                    let mut sv = x;

                    // We'll only ever use two Chebyshev polynomials,
                    // so make sure we keep track so we can stop after the second:
                    // (Note that, if an index is zero, we already initialized it above.)
                    let mut n_polynomials_so_far =
                        u8::from(hue_index == 0 || saturation_and_value_index == 0);

                    // The rest of the Chebyshev polynomials are defined inductively
                    // by a recurrence relation in terms of the two last polynomials:
                    let mut second_to_last = 1_f64;
                    let mut last = x;
                    'chebyshev: for i in 1.. {
                        // Chebyshev polynomial recurrence relation:
                        let y = 2. * x * last - second_to_last;

                        // Check if either value chose this index,
                        // and, if so, set its value accordingly:
                        if hue_index == i {
                            n_polynomials_so_far += 1;
                            h = 0.5 + 0.5 * y;
                        } else if saturation_and_value_index == i {
                            n_polynomials_so_far += 1;
                            sv = 0.5 + 0.5 * y;
                        }

                        // Check if we're done:
                        if n_polynomials_so_far == 2 {
                            break 'chebyshev;
                        }

                        debug_assert!(i < 100, "Suspicious amount of looping!");

                        // Update for the next loop iteration:
                        second_to_last = last;
                        last = y;
                    }

                    // Downsample from `f64` to `f32` (since we're only on [0, 1]):
                    (h as f32, sv as f32)
                };

                // Tease apart saturation and value, ensuring that
                // at least one of them is 1 at all times:
                let (s, v) = {
                    let double_sv = 2. * sv;
                    (double_sv.min(1.), (2. - double_sv).min(1.))
                };

                // Convert from HSV to RGB:
                let lo = f32::from(*color_range.start()) / 3.;
                let hi = f32::from(*color_range.end()) / 3.;
                let h = lo + ((hi - lo) * h);
                let RGB { r, g, b } = HSV { h, s, v }.to_rgb();
                let pixel = Rgb([r, g, b].map(quantize));

                // Draw the pixel we just computed:
                let () = im.put_pixel(x, y, pixel);
            }
        }

        // Save the image as a PNG:
        let () = im.save(format!("tag_{tag_index}.png")).unwrap();
    }
}

#[inline]
fn quantize(f: f32) -> u8 {
    debug_assert!(f >= 0., "Can't quantize a non-unit float: {f:?}");
    debug_assert!(f <= 1., "Can't quantize a non-unit float: {f:?}");
    (f * const { u8::MAX as f32 }) as u8
}

/// Iterate through tuples of indices sorted by their sum:
/// e.g. (0, 1), (1, 0), (0, 2), (1, 1), (2, 0), (0, 3), ...
#[inline]
fn color_range_and_hsv_indices() -> impl Iterator<Item = (RangeInclusive<u8>, usize, usize)> {
    pbt::exhaust()
        .map(|((lo, hi), (h, (sv, ())))| {
            // Un-nest the tuple:
            ((lo, hi), h, sv)
        })
        .filter(|&((lo, hi), h, sv)| 0 <= lo && lo < 3 && 0 < hi && hi <= 3 && lo < hi && h != sv)
        .map(|((lo, hi), h, sv)| (lo..=hi, h, sv))
}
