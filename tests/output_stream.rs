#![cfg(target_os = "linux")]

use std::{io, time::Duration};

use linux_video_capture::{
    buffer::{Flags, Type},
    io::traits::{OutputStream, Stream},
    prelude::{Device, MmapStream},
    video::Output,
};

#[test]
#[ignore = "requires an isolated single-planar vivid output node"]
fn mmap_output_recycles_filled_buffers() -> io::Result<()> {
    let path = std::env::var_os("V4L2_OUTPUT_DEVICE").expect("set V4L2_OUTPUT_DEVICE");
    let device = Device::with_path(path)?;
    let format = Output::format(&device)?;
    println!(
        "Output format: {}x{} {}",
        format.width, format.height, format.fourcc
    );
    let mut stream = MmapStream::with_buffers(&device, Type::VideoOutput, 2)?;
    stream.set_timeout(Duration::from_secs(1));

    for phase in ["first", "restart"] {
        let mut completed = 0;
        for frame_no in 1..=6 {
            let (buffer, metadata) = OutputStream::next(&mut stream).map_err(|err| {
                println!("{phase} frame {frame_no}: {err}");
                err
            })?;
            let bytes = metadata.bytesused;
            let returned = metadata.flags.contains(Flags::MAPPED);
            println!("{phase} frame {frame_no}: returned={returned} bytes={bytes}");
            if returned {
                assert_eq!(bytes, format.size);
                completed += 1;
            }

            buffer[..format.size as usize].fill(0x80);
            metadata.flags = Flags::empty();
            metadata.bytesused = format.size;
            metadata.field = format.field_order as u32;
        }
        assert!(
            completed >= 2,
            "{phase}: only {completed} completed buffers"
        );
        stream.stop()?;
    }
    Ok(())
}
