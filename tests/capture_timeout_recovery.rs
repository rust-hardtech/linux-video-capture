//! The tests share one V4L2 capture device. Run with `--ignored --test-threads=1`
//! and set `V4L2_CAPTURE_DEVICE` to a device that supports 1 fps, such as vivid.

use std::io;
use std::time::Duration;

use linux_video_capture::buffer::Type;
use linux_video_capture::io::traits::{CaptureStream, Stream};
use linux_video_capture::prelude::{Device, MmapStream, UserptrStream};
use linux_video_capture::video::{capture::Parameters, Capture};

#[test]
#[ignore = "requires a V4L2 capture device with a low frame rate, such as vivid"]
fn mmap_resumes_after_capture_timeout() -> io::Result<()> {
    for manual_start in [true, false] {
        let device = slow_capture_device()?;
        let mut stream = MmapStream::new(&device, Type::VideoCapture)?;
        if manual_start {
            stream.start()?;
        }
        println!("manual_start={manual_start}");
        assert_timeout_recovery(|timeout| {
            stream.set_timeout(timeout);
            let (_, metadata) = stream.next()?;
            Ok((metadata.sequence, metadata.bytesused))
        })?;
    }
    Ok(())
}

#[test]
#[ignore = "requires a V4L2 capture device with a low frame rate, such as vivid"]
fn userptr_resumes_after_capture_timeout() -> io::Result<()> {
    for manual_start in [true, false] {
        let device = slow_capture_device()?;
        let mut stream = UserptrStream::new(&device, Type::VideoCapture)?;
        if manual_start {
            stream.start()?;
        }
        println!("manual_start={manual_start}");
        assert_timeout_recovery(|timeout| {
            stream.set_timeout(timeout);
            let (_, metadata) = stream.next()?;
            Ok((metadata.sequence, metadata.bytesused))
        })?;
    }
    Ok(())
}

fn slow_capture_device() -> io::Result<Device> {
    let path = std::env::var_os("V4L2_CAPTURE_DEVICE").expect("set V4L2_CAPTURE_DEVICE");
    let device = Device::with_path(&path)?;
    let format = device.format()?;
    let interval = device.set_params(&Parameters::with_fps(1))?.interval;
    println!(
        "device={path:?} format={} interval={interval}",
        format.fourcc
    );
    Ok(device)
}

fn assert_timeout_recovery(
    mut read_frame: impl FnMut(Duration) -> io::Result<(u32, u32)>,
) -> io::Result<()> {
    let frame_wait = Duration::from_secs(2);
    let (first_sequence, first_bytes) = read_frame(frame_wait)?;
    println!("first sequence={first_sequence} bytes={first_bytes}");
    assert!(first_bytes > 0);

    for attempt in 1..=2 {
        let result = read_frame(Duration::from_millis(1));
        println!("short wait {attempt}: {result:?}");
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
    }

    let result = read_frame(frame_wait);
    println!("recovery: {result:?}");
    let (resumed_sequence, resumed_bytes) = result?;
    assert!(resumed_sequence > first_sequence);
    assert!(resumed_bytes > 0);
    Ok(())
}
