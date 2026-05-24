use ndarray::Array4;
use rand_chacha::ChaCha8Rng;

use crate::ml::layers::*;
use crate::ml::model::SequentialModel;
use crate::ml::tensor;
use crate::models::signal::Spectrogram;

/// CNN classifier for signal spectrogram classification
pub struct SignalCnn {
    model: SequentialModel,
    input_size: usize,
}

impl SignalCnn {
    /// Build CNN: [1,16,16] -> Conv(8) -> Conv(16) -> Dense(64) -> Softmax
    /// Compact architecture for fast inference in simulation
    pub fn new(num_classes: usize, rng: &mut ChaCha8Rng) -> Self {
        let input_size = 16;

        let model = SequentialModel::new("signal_classifier")
            // Conv block 1: [1,16,16] -> [8,16,16] -> [8,8,8]
            .add(Box::new(Conv2D::new(1, 8, 3, 1, 1, rng)))
            .add(Box::new(ReLU))
            .add(Box::new(MaxPool2D::new(2)))
            // Conv block 2: [8,8,8] -> [16,8,8] -> [16,4,4]
            .add(Box::new(Conv2D::new(8, 16, 3, 1, 1, rng)))
            .add(Box::new(ReLU))
            .add(Box::new(MaxPool2D::new(2)))
            // Flatten: 16*4*4 = 256
            .add(Box::new(Flatten))
            // Dense layers
            .add(Box::new(Dense::new(256, 64, rng)))
            .add(Box::new(ReLU))
            .add(Box::new(Dense::new(64, num_classes, rng)))
            .add(Box::new(Softmax));

        Self { model, input_size }
    }

    /// Classify a spectrogram, returning class probabilities
    pub fn classify(&self, spectrogram: &Spectrogram) -> Vec<f32> {
        let resized = tensor::resize_2d(&spectrogram.data, self.input_size, self.input_size);

        // Normalize to [0, 1]
        let min_val = resized.iter().cloned().fold(f32::INFINITY, f32::min);
        let max_val = resized.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let range = (max_val - min_val).max(1e-6);
        let normalized = resized.mapv(|x| (x - min_val) / range);

        // Create batch of 1: [1, 1, 16, 16]
        let mut input = Array4::<f32>::zeros((1, 1, self.input_size, self.input_size));
        for h in 0..self.input_size {
            for w in 0..self.input_size {
                input[[0, 0, h, w]] = normalized[[h, w]];
            }
        }

        let output = self.model.forward(&input);
        output.row(0).to_vec()
    }

    /// Get the predicted class and confidence
    pub fn predict(&self, spectrogram: &Spectrogram) -> (usize, f32) {
        let probs = self.classify(spectrogram);
        let (best_class, &best_prob) = probs.iter().enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .unwrap_or((0, &0.0));
        (best_class, best_prob)
    }
}
