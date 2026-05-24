use super::layers::Layer;
use super::tensor::{self, Tensor2D, Tensor4D};

pub struct SequentialModel {
    pub layers: Vec<Box<dyn Layer>>,
}

impl SequentialModel {
    pub fn new(_name: &str) -> Self {
        Self {
            layers: Vec::new(),
        }
    }

    pub fn add(mut self, layer: Box<dyn Layer>) -> Self {
        self.layers.push(layer);
        self
    }

    /// Forward pass: handles 4D->2D transition at Flatten layer
    pub fn forward(&self, input: &Tensor4D) -> Tensor2D {
        let mut current_4d = input.clone();
        let mut in_2d_mode = false;
        let mut current_2d = Tensor2D::zeros((0, 0));

        for layer in &self.layers {
            if layer.name() == "Flatten" {
                // Transition from 4D to 2D
                current_2d = tensor::flatten_4d(&current_4d);
                in_2d_mode = true;
                continue;
            }

            if in_2d_mode {
                current_2d = layer.forward_2d(&current_2d);
            } else {
                current_4d = layer.forward_4d(&current_4d);
            }
        }

        if !in_2d_mode {
            // All 4D, flatten at end
            tensor::flatten_4d(&current_4d)
        } else {
            current_2d
        }
    }

    /// Forward pass for purely 2D models (e.g., waveform generator)
    pub fn forward_2d(&self, input: &Tensor2D) -> Tensor2D {
        let mut current = input.clone();
        for layer in &self.layers {
            current = layer.forward_2d(&current);
        }
        current
    }
}
