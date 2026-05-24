use ndarray::Array1;
use rand_chacha::ChaCha8Rng;

use super::initializers;
use super::tensor::{self, Tensor2D, Tensor4D};

/// Trait for all neural network layers
pub trait Layer: Send + Sync {
    fn forward_4d(&self, _input: &Tensor4D) -> Tensor4D {
        panic!("{} does not support 4D forward", self.name());
    }
    fn forward_2d(&self, _input: &Tensor2D) -> Tensor2D {
        panic!("{} does not support 2D forward", self.name());
    }
    fn name(&self) -> &str;
}

/// 2D Convolution layer
pub struct Conv2D {
    pub weights: Tensor4D, // [out_channels, in_channels, kh, kw]
    pub bias: Array1<f32>, // [out_channels]
    pub stride: usize,
    pub padding: usize,
}

impl Conv2D {
    pub fn new(
        in_channels: usize,
        out_channels: usize,
        kernel_size: usize,
        stride: usize,
        padding: usize,
        rng: &mut ChaCha8Rng,
    ) -> Self {
        let fan_in = in_channels * kernel_size * kernel_size;
        let total = out_channels * in_channels * kernel_size * kernel_size;
        let weights_flat = initializers::he_init(fan_in, total, rng);
        let weights = weights_flat
            .into_shape_with_order((out_channels, in_channels, kernel_size, kernel_size))
            .unwrap();
        let bias = Array1::zeros(out_channels);
        Self { weights, bias, stride, padding }
    }
}

impl Layer for Conv2D {
    fn forward_4d(&self, input: &Tensor4D) -> Tensor4D {
        let padded = if self.padding > 0 {
            tensor::pad_4d(input, self.padding)
        } else {
            input.clone()
        };

        let (batch, _in_ch, in_h, in_w) = (
            padded.shape()[0], padded.shape()[1], padded.shape()[2], padded.shape()[3],
        );
        let (out_ch, in_ch, kh, kw) = (
            self.weights.shape()[0], self.weights.shape()[1],
            self.weights.shape()[2], self.weights.shape()[3],
        );
        let out_h = (in_h - kh) / self.stride + 1;
        let out_w = (in_w - kw) / self.stride + 1;

        let mut output = Tensor4D::zeros((batch, out_ch, out_h, out_w));

        for b in 0..batch {
            for oc in 0..out_ch {
                for oh in 0..out_h {
                    for ow in 0..out_w {
                        let mut sum = self.bias[oc];
                        for ic in 0..in_ch {
                            for khi in 0..kh {
                                for kwi in 0..kw {
                                    let ih = oh * self.stride + khi;
                                    let iw = ow * self.stride + kwi;
                                    sum += padded[[b, ic, ih, iw]] * self.weights[[oc, ic, khi, kwi]];
                                }
                            }
                        }
                        output[[b, oc, oh, ow]] = sum;
                    }
                }
            }
        }
        output
    }

    fn name(&self) -> &str { "Conv2D" }
}

/// ReLU activation
pub struct ReLU;

impl Layer for ReLU {
    fn forward_4d(&self, input: &Tensor4D) -> Tensor4D {
        input.mapv(|x| x.max(0.0))
    }
    fn forward_2d(&self, input: &Tensor2D) -> Tensor2D {
        input.mapv(|x| x.max(0.0))
    }
    fn name(&self) -> &str { "ReLU" }
}

/// 2x2 stride-2 Max Pooling
pub struct MaxPool2D {
    pub pool_size: usize,
}

impl MaxPool2D {
    pub fn new(pool_size: usize) -> Self {
        Self { pool_size }
    }
}

impl Layer for MaxPool2D {
    fn forward_4d(&self, input: &Tensor4D) -> Tensor4D {
        let (batch, channels, h, w) = (
            input.shape()[0], input.shape()[1], input.shape()[2], input.shape()[3],
        );
        let out_h = h / self.pool_size;
        let out_w = w / self.pool_size;
        let mut output = Tensor4D::from_elem((batch, channels, out_h, out_w), f32::NEG_INFINITY);

        for b in 0..batch {
            for c in 0..channels {
                for oh in 0..out_h {
                    for ow in 0..out_w {
                        for ph in 0..self.pool_size {
                            for pw in 0..self.pool_size {
                                let ih = oh * self.pool_size + ph;
                                let iw = ow * self.pool_size + pw;
                                if ih < h && iw < w {
                                    let val = input[[b, c, ih, iw]];
                                    if val > output[[b, c, oh, ow]] {
                                        output[[b, c, oh, ow]] = val;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        output
    }

    fn name(&self) -> &str { "MaxPool2D" }
}

/// Flatten 4D to 2D
pub struct Flatten;

impl Layer for Flatten {
    fn forward_4d(&self, input: &Tensor4D) -> Tensor4D {
        // This is a special case — handled by SequentialModel
        input.clone()
    }
    fn forward_2d(&self, input: &Tensor2D) -> Tensor2D {
        input.clone()
    }
    fn name(&self) -> &str { "Flatten" }
}

/// Dense (fully connected) layer
pub struct Dense {
    pub weights: Tensor2D, // [out_features, in_features]
    pub bias: Array1<f32>,
}

impl Dense {
    pub fn new(in_features: usize, out_features: usize, rng: &mut ChaCha8Rng) -> Self {
        let total = out_features * in_features;
        let weights_flat = initializers::he_init(in_features, total, rng);
        let weights = weights_flat
            .into_shape_with_order((out_features, in_features))
            .unwrap();
        let bias = Array1::zeros(out_features);
        Self { weights, bias }
    }
}

impl Layer for Dense {
    fn forward_2d(&self, input: &Tensor2D) -> Tensor2D {
        // output = input @ weights^T + bias
        let batch = input.shape()[0];
        let out_features = self.weights.shape()[0];
        let mut output = Tensor2D::zeros((batch, out_features));

        for b in 0..batch {
            for o in 0..out_features {
                let mut sum = self.bias[o];
                for i in 0..input.shape()[1] {
                    sum += input[[b, i]] * self.weights[[o, i]];
                }
                output[[b, o]] = sum;
            }
        }
        output
    }

    fn name(&self) -> &str { "Dense" }
}

/// Softmax layer
pub struct Softmax;

impl Layer for Softmax {
    fn forward_2d(&self, input: &Tensor2D) -> Tensor2D {
        let batch = input.shape()[0];
        let features = input.shape()[1];
        let mut output = Tensor2D::zeros((batch, features));

        for b in 0..batch {
            let max_val = input.row(b).iter().cloned().fold(f32::NEG_INFINITY, f32::max);
            let mut sum = 0.0f32;
            for f in 0..features {
                let exp_val = (input[[b, f]] - max_val).exp();
                output[[b, f]] = exp_val;
                sum += exp_val;
            }
            for f in 0..features {
                output[[b, f]] /= sum;
            }
        }
        output
    }

    fn name(&self) -> &str { "Softmax" }
}

/// Tanh activation (for generator output)
pub struct Tanh;

impl Layer for Tanh {
    fn forward_2d(&self, input: &Tensor2D) -> Tensor2D {
        input.mapv(|x| x.tanh())
    }
    fn name(&self) -> &str { "Tanh" }
}
