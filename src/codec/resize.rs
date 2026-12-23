fn cubic(x: f64) -> f64 {
    let x = x.abs();
    if x < 1. {
        (1.5 * x - 2.5) * x * x + 1.
    } else if x < 2. {
        ((-0.5 * x + 2.5) * x - 4.) * x + 2.
    } else {
        0.
    }
}

/// For each output position, the first input position and the weights from there on.
fn weights(from: u32, to: u32) -> Vec<(usize, Vec<f32>)> {
    let scale = f64::from(from) / f64::from(to);
    let stretch = scale.max(1.);
    (0..to)
        .map(|i| {
            let center = (f64::from(i) + 0.5) * scale;
            let first = (center - 2. * stretch).round().max(0.) as u32;
            let last = ((center + 2. * stretch).round() as u32).min(from);
            let weights: Vec<f64> = (first..last)
                .map(|x| cubic((f64::from(x) + 0.5 - center) / stretch))
                .collect();
            let sum: f64 = weights.iter().sum();
            let weights = weights.iter().map(|w| (w / sum) as f32).collect();
            (first as usize, weights)
        })
        .collect()
}

/// Resizes RGB8 pixels with a bicubic filter, widened when shrinking.
pub fn bicubic(pixels: &[u8], from: (u32, u32), to: (u32, u32)) -> Vec<u8> {
    let stride = from.0 as usize * 3;
    let columns = weights(from.0, to.0);
    let rows: Vec<Vec<f32>> = pixels
        .chunks_exact(stride)
        .map(|row| {
            let pixel = |(first, weights): &(usize, Vec<f32>)| {
                let mut sum = [0f32; 3];
                let source = row[first * 3..].as_chunks::<3>().0;
                for (weight, rgb) in weights.iter().zip(source) {
                    for c in 0..3 {
                        sum[c] += weight * f32::from(rgb[c]);
                    }
                }
                sum
            };
            columns.iter().flat_map(pixel).collect()
        })
        .collect();
    weights(from.1, to.1)
        .iter()
        .flat_map(|(first, weights)| {
            let rows = &rows;
            (0..to.0 as usize * 3).map(move |x| {
                let sum: f32 = weights
                    .iter()
                    .zip(&rows[*first..])
                    .map(|(weight, row)| weight * row[x])
                    .sum();
                sum.round().clamp(0., 255.) as u8
            })
        })
        .collect()
}

#[test]
fn bicubic_keeps_a_flat_color_and_the_same_size() {
    let flat = [10u8, 200, 255].repeat(100 * 50);
    assert_eq!(
        bicubic(&flat, (100, 50), (48, 27)),
        [10u8, 200, 255].repeat(48 * 27)
    );
    assert_eq!(
        bicubic(&[10u8, 200, 255], (1, 1), (4, 3)),
        [10u8, 200, 255].repeat(12)
    );
    let noise: Vec<u8> = (0..9 * 7 * 3).map(|i| (i * 37 % 256) as u8).collect();
    assert_eq!(bicubic(&noise, (9, 7), (9, 7)), noise);
}
