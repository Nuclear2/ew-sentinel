use ndarray::Array1;
use rand_chacha::ChaCha8Rng;
use rand_distr::{Distribution, Normal};

/// He initialization for ReLU networks: N(0, sqrt(2/fan_in))
pub fn he_init(fan_in: usize, size: usize, rng: &mut ChaCha8Rng) -> Array1<f32> {
    let std = (2.0 / fan_in as f64).sqrt();
    let normal = Normal::new(0.0, std).unwrap();
    Array1::from_shape_fn(size, |_| normal.sample(rng) as f32)
}
