//%%%%%%%%%%%%%%%% SETTINGS %%%%%%%%%%%%%%%%//
const N_TAGS: usize = 10;
const LG_IMAGE_SIDE_LENGTH: u8 = 10;
//%%%%%%%%%%%%%%%% SETTINGS %%%%%%%%%%%%%%%%//

use {
    bracket_color::{hsv::HSV, rgb::RGB},
    image::{Rgb, RgbImage},
};

const IMAGE_SIDE_LENGTH: u32 = 1 << LG_IMAGE_SIDE_LENGTH;
const N_PIXELS: usize = 1 << (LG_IMAGE_SIDE_LENGTH << 1);

fn main() {
    for (tag_index, chebyshev_polynomial_indices) in hsv_indices().take(N_TAGS).enumerate() {
        let (hue_index, saturation_index, value_index) = chebyshev_polynomial_indices;

        let mut im = RgbImage::new(IMAGE_SIDE_LENGTH, IMAGE_SIDE_LENGTH);
        for y in 0..IMAGE_SIDE_LENGTH {
            for x in 0..IMAGE_SIDE_LENGTH {
                let (h, s, v) = {
                    let unrolled = hilbert_curve::convert_2d_to_1d(
                        x as usize,
                        y as usize,
                        const { IMAGE_SIDE_LENGTH as usize },
                    );

                    #[expect(clippy::cast_precision_loss, reason = "acceptable")]
                    let x = unrolled as f64 * const { 1. / (N_PIXELS as f64) };

                    // Chebyshev polynomials:

                    let mut h = 1.;
                    let mut s = 1.;
                    let mut v = 1.;

                    let mut n_polynomials_so_far =
                        u8::from(hue_index == 0 || saturation_index == 0 || value_index == 0);

                    if hue_index == 1 {
                        n_polynomials_so_far += 1;
                        h = 0.5 + 0.5 * x;
                    } else if saturation_index == 1 {
                        n_polynomials_so_far += 1;
                        s = 0.5 + 0.5 * x;
                    } else if value_index == 1 {
                        n_polynomials_so_far += 1;
                        v = 0.5 + 0.5 * x;
                    }

                    let mut second_to_last = 1_f64;
                    let mut last = x;
                    'chebyshev: for i in 2.. {
                        let y = 2. * x * last - second_to_last;

                        if hue_index == i {
                            n_polynomials_so_far += 1;
                            h = 0.5 + 0.5 * y;
                        } else if saturation_index == i {
                            n_polynomials_so_far += 1;
                            s = 0.5 + 0.5 * y;
                        } else if value_index == i {
                            n_polynomials_so_far += 1;
                            v = 0.5 + 0.5 * y;
                        }

                        if n_polynomials_so_far == 3 {
                            break 'chebyshev;
                        }

                        second_to_last = last;
                        last = y;
                    }

                    (h as f32, s as f32, v as f32)
                };

                let RGB { r, g, b } = HSV { h, s, v }.to_rgb();
                let pixel = Rgb([r, g, b].map(|f| (f * const { u8::MAX as f32 }) as u8));
                let () = im.put_pixel(x, y, pixel);
            }
        }

        let () = im.save(format!("tag_{tag_index}.png")).unwrap();
    }
}

#[inline]
fn hsv_indices() -> impl Iterator<Item = (usize, usize, usize)> {
    pbt::exhaust()
        .map(|(h, (s, (v, ())))| (h, s, v))
        .filter(|&(h, s, v)| h != s && h != v && s != v)
}
