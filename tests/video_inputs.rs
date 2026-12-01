#![cfg(target_os = "linux")]

use std::{io, time::Duration};

use linux_video_capture::{
    buffer::Type,
    io::{mmap::Stream, traits::CaptureStream},
    video::Capture,
    Device,
};

#[test]
#[ignore = "requires an isolated single-planar vivid capture node with Webcam and HDMI inputs"]
fn switches_capture_inputs_and_reads_a_frame() -> io::Result<()> {
    let device = Device::with_path(std::env::var_os("V4L2_CAPTURE_DEVICE").unwrap())?;
    let inputs = device.enum_inputs()?;
    let original = device.input()?;
    let webcam = inputs
        .iter()
        .find(|input| input.name.starts_with("Webcam"))
        .unwrap();
    let hdmi = inputs
        .iter()
        .find(|input| input.name.starts_with("HDMI"))
        .unwrap();
    let missing = inputs.last().unwrap().index + 1;
    assert_eq!(original, webcam.index);
    assert!(inputs
        .iter()
        .map(|input| input.index)
        .eq(0..inputs.len() as u32));
    println!("Available inputs: {inputs:?}");

    let initial = device.format()?;
    device.set_input(hdmi.index)?;
    let capture = (|| -> io::Result<_> {
        let selected = device.input()?;
        let format = device.format()?;
        let rejected = device.set_input(missing);
        let after_rejection = device.input()?;
        let mut stream = Stream::with_buffers(&device, Type::VideoCapture, 4)?;
        stream.set_timeout(Duration::from_secs(2));
        let (frame, metadata) = stream.next()?;
        Ok((
            selected,
            format,
            rejected,
            after_rejection,
            frame.len(),
            metadata.bytesused,
        ))
    })();
    device.set_input(original)?;

    let (selected, format, rejected, after_rejection, buffer_size, payload_size) = capture?;
    let restored = device.format()?;
    println!(
        "Input {original} ({}x{}) -> {selected} ({}x{}, {payload_size} bytes) -> {} ({}x{})",
        initial.width,
        initial.height,
        format.width,
        format.height,
        device.input()?,
        restored.width,
        restored.height
    );
    assert_eq!(selected, hdmi.index);
    assert_ne!(
        (format.width, format.height),
        (initial.width, initial.height)
    );
    assert_eq!(rejected.unwrap_err().raw_os_error(), Some(libc::EINVAL));
    assert_eq!(after_rejection, selected);
    assert!(payload_size > 0 && payload_size as usize <= buffer_size);
    assert_eq!(device.input()?, original);
    assert_eq!(
        (restored.width, restored.height),
        (initial.width, initial.height)
    );
    Ok(())
}

#[test]
#[ignore = "requires a vivid output node"]
fn enumeration_propagates_an_unsupported_ioctl() -> io::Result<()> {
    let output = Device::with_path(std::env::var_os("V4L2_OUTPUT_DEVICE").unwrap())?;
    let error = output.enum_inputs().unwrap_err();
    println!("Enumerating inputs on an output node: {error}");
    assert_eq!(error.raw_os_error(), Some(libc::ENOTTY));
    Ok(())
}
