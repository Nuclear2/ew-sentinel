use ndarray::{Array2, Array4};

pub type Tensor2D = Array2<f32>;
pub type Tensor4D = Array4<f32>;

/// Flatten a 4D tensor [batch, channels, h, w] to 2D [batch, channels*h*w]
pub fn flatten_4d(input: &Tensor4D) -> Tensor2D {
    let shape = input.shape();
    let batch = shape[0];
    let flat_size = shape[1] * shape[2] * shape[3];
    let mut output = Tensor2D::zeros((batch, flat_size));
    for b in 0..batch {
        let mut idx = 0;
        for c in 0..shape[1] {
            for h in 0..shape[2] {
                for w in 0..shape[3] {
                    output[[b, idx]] = input[[b, c, h, w]];
                    idx += 1;
                }
            }
        }
    }
    output
}

/// Zero-pad a 4D tensor along spatial dimensions
pub fn pad_4d(input: &Tensor4D, pad: usize) -> Tensor4D {
    let shape = input.shape();
    let (batch, channels, h, w) = (shape[0], shape[1], shape[2], shape[3]);
    let new_h = h + 2 * pad;
    let new_w = w + 2 * pad;
    let mut output = Tensor4D::zeros((batch, channels, new_h, new_w));

    for b in 0..batch {
        for c in 0..channels {
            for hi in 0..h {
                for wi in 0..w {
                    output[[b, c, hi + pad, wi + pad]] = input[[b, c, hi, wi]];
                }
            }
        }
    }
    output
}

/// Resize a 2D array (single-channel image) to target size using bilinear interpolation
pub fn resize_2d(input: &Array2<f32>, target_h: usize, target_w: usize) -> Array2<f32> {
    let (src_h, src_w) = (input.shape()[0], input.shape()[1]);
    let mut output = Array2::zeros((target_h, target_w));

    for th in 0..target_h {
        for tw in 0..target_w {
            let src_y = th as f64 * (src_h - 1) as f64 / (target_h - 1).max(1) as f64;
            let src_x = tw as f64 * (src_w - 1) as f64 / (target_w - 1).max(1) as f64;

            let y0 = src_y.floor() as usize;
            let x0 = src_x.floor() as usize;
            let y1 = (y0 + 1).min(src_h - 1);
            let x1 = (x0 + 1).min(src_w - 1);

            let fy = src_y - y0 as f64;
            let fx = src_x - x0 as f64;

            let val = input[[y0, x0]] as f64 * (1.0 - fy) * (1.0 - fx)
                + input[[y1, x0]] as f64 * fy * (1.0 - fx)
                + input[[y0, x1]] as f64 * (1.0 - fy) * fx
                + input[[y1, x1]] as f64 * fy * fx;

            output[[th, tw]] = val as f32;
        }
    }
    output
}
