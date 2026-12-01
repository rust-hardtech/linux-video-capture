# Linux Video Capture

Linux Video Capture opens Video4Linux2 (V4L2) devices from Rust. It can list devices, query capture formats and controls, and read frames from memory-mapped buffers. A standard UVC webcam is enough to try it when the Linux driver exposes a streaming capture node under `/dev/video*`.

## Capture a few frames

On Linux, install a stable Rust toolchain, libclang, and the Linux userspace API headers. On Debian or Ubuntu, the build dependencies are `libclang-dev` and `linux-libc-dev`. The optional `v4l-utils` package provides `v4l2-ctl` for inspecting the camera.

Use `v4l2-ctl --list-devices` to find the camera, then `v4l2-ctl --device /dev/video0 --info` to check the node's capabilities. Some cameras also expose a metadata node. Choose a node that reports both `Video Capture` and `Streaming`, and make sure your account has read and write access to it.

The bundled example opens `/dev/video0` and uses the format already configured on that device:

```sh
cargo run --example stream_capture_mmap
```

After a warm-up frame, the example prints the sequence number, timestamp, and buffer length for each of four frames, followed by capture throughput. For another device node, open its path with `linux_video_capture::Device::with_path` in your application.

## Use the library

Add the checkout as a path dependency in your application's Cargo manifest:

```toml
[dependencies]
linux-video-capture = { path = "../linux-video-capture" }
```

The Rust import name is `linux_video_capture`. Use `Device` to open a capture node and `io::mmap::Stream` with `Type::VideoCapture` to read frames. The returned buffer is borrowed from the stream. Copy it before advancing the stream if your application needs to retain it.

Use `Capture::try_format(&device, &requested)` to preview the driver-adjusted
dimensions, stride, and buffer size while keeping the current format in use.
`Output::try_format` provides the same check for output devices.

On capture nodes with multiple input connectors, use `Device::enum_inputs()`
to list their names and indices and `Device::input()` to read the active index.
Call `Device::set_input(index)` before negotiating a format or starting a
stream, since switching inputs can change the current format.

## Verify the build

```sh
cargo test -p linux-video-capture
cargo doc -p linux-video-capture --no-deps
```

The test command can run on a Linux host without a camera. Run the capture example with an attached camera to verify device access and frame delivery.

The default `v4l2` feature uses the kernel API directly. To check the alternate `libv4l` backend, install `libv4l-dev` on Debian or Ubuntu and select it separately:

```sh
cargo check -p linux-video-capture --no-default-features --features libv4l --all-targets
```

## License

[MIT](LICENSE.txt)
