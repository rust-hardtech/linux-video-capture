#![cfg(all(target_os = "linux", feature = "v4l2"))]

use linux_video_capture::{
    format::{Flags, Quantization},
    video::Capture,
    Device, Format,
};

#[test]
#[ignore = "requires an isolated single-planar vivid capture node"]
fn capture_negotiates_the_requested_quantization() {
    let path = std::env::var_os("V4L2_CAPTURE_DEVICE").unwrap();
    let device = Device::with_path(path).unwrap();
    let current = device.format().unwrap();

    let mut request = Format::new(current.width, current.height, current.fourcc);
    request.field_order = current.field_order;
    request.colorspace = current.colorspace;
    request.flags = Flags::SET_CSC;
    request.quantization = match current.quantization {
        Quantization::FullRange => Quantization::LimitedRange,
        _ => Quantization::FullRange,
    };

    let preview = device.try_format(&request).unwrap();
    let after_preview = device.format().unwrap();
    assert_eq!(
        after_preview.quantization as u32,
        current.quantization as u32
    );
    assert_eq!(preview.quantization as u32, request.quantization as u32);

    let applied = device.set_format(&request).unwrap();
    let read_back = device.format().unwrap();
    assert_eq!(applied.quantization as u32, request.quantization as u32);
    assert_eq!(read_back.quantization as u32, request.quantization as u32);
}
