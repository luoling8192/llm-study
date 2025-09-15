use candle_core::{Device, Tensor};

fn main() {
    let device = Device::Cpu;
    let image = Tensor::randn(0f32, 1.0, (28,28), &device);
    println!("image: {:?}", image);
}
