#![cfg(target_os = "linux")]

use linux_video_capture::{
    buffer::Type,
    io::{mmap::Stream, traits::CaptureStream},
    video::{Capture, Output},
    Device, Format,
};
use std::time::Duration;

#[test]
#[ignore = "requires a single-planar vivid webcam capture node"]
fn capture_preview_keeps_the_active_stream_running() {
    let path = std::env::var_os("V4L2_CAPTURE_DEVICE").unwrap();
    let device = Device::with_path(path).unwrap();
    let current = Capture::format(&device).unwrap();
    let request = Format::new(123, 101, current.fourcc);
    let mut stream = Stream::with_buffers(&device, Type::VideoCapture, 4).unwrap();
    stream.set_timeout(Duration::from_secs(2));

    let (frame, meta) = stream.next().unwrap();
    let previous_frame = (frame.len(), meta.sequence);
    let preview = Capture::try_format(&device, &request).unwrap();
    assert_ne!(
        (preview.width, preview.height),
        (request.width, request.height)
    );
    assert_ne!(
        (preview.width, preview.height),
        (current.width, current.height)
    );
    assert!(preview.stride > 0 && preview.size > 0);
    assert_eq!(
        format!("{:?}", Capture::format(&device).unwrap()),
        format!("{current:?}")
    );

    let (frame, meta) = stream.next().unwrap();
    assert_eq!(frame.len(), previous_frame.0);
    assert!(meta.sequence > previous_frame.1);
    drop(stream);

    let applied = Capture::set_format(&device, &request).unwrap();
    let restored = Capture::set_format(&device, &current).unwrap();
    assert_eq!(format!("{applied:?}"), format!("{preview:?}"));
    assert_eq!(format!("{restored:?}"), format!("{current:?}"));
}

#[test]
#[ignore = "requires a single-planar vivid output node"]
fn output_preview_keeps_the_active_format() {
    let path = std::env::var_os("V4L2_OUTPUT_DEVICE").unwrap();
    let device = Device::with_path(path).unwrap();
    let current = Output::format(&device).unwrap();
    let request = Format::new(321, 243, current.fourcc);

    let preview = Output::try_format(&device, &request).unwrap();
    assert_ne!(
        (preview.width, preview.height),
        (current.width, current.height)
    );
    assert!(preview.stride > 0 && preview.size > 0);
    assert_eq!(
        format!("{:?}", Output::format(&device).unwrap()),
        format!("{current:?}")
    );

    let applied = Output::set_format(&device, &request).unwrap();
    let restored = Output::set_format(&device, &current).unwrap();
    assert_eq!(format!("{applied:?}"), format!("{preview:?}"));
    assert_eq!(format!("{restored:?}"), format!("{current:?}"));
}
