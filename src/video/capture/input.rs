use std::convert::TryFrom;
use std::{io, mem};

use crate::device::Device;
use crate::v4l2::{ioctl, vidioc};
use crate::v4l_sys::v4l2_input;

/// A driver-reported video input on a capture device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
    /// Index used to select this input.
    pub index: u32,
    /// Display name reported by the driver.
    pub name: String,
}

impl Device {
    /// Enumerates the video inputs on this capture device.
    pub fn enum_inputs(&self) -> io::Result<Vec<Input>> {
        let mut inputs = Vec::new();
        let handle = self.handle();
        for index in 0..=u32::MAX {
            let mut raw = v4l2_input {
                index,
                ..unsafe { mem::zeroed() }
            };
            // SAFETY: ENUMINPUT takes a pointer to an initialized v4l2_input.
            let result = unsafe {
                ioctl(
                    handle.fd(),
                    vidioc::VIDIOC_ENUMINPUT,
                    (&mut raw as *mut v4l2_input).cast(),
                )
            };
            match result {
                Ok(()) => {
                    let name = raw.name.split(|&byte| byte == 0).next().unwrap_or_default();
                    inputs.push(Input {
                        index: raw.index,
                        name: String::from_utf8_lossy(name).into_owned(),
                    });
                }
                Err(err) if err.raw_os_error() == Some(libc::EINVAL) => break,
                Err(err) => return Err(err),
            }
        }
        Ok(inputs)
    }

    /// Returns the currently selected video input index.
    pub fn input(&self) -> io::Result<u32> {
        let mut index: libc::c_int = 0;
        // SAFETY: G_INPUT writes one C integer to the supplied pointer.
        unsafe {
            ioctl(
                self.handle().fd(),
                vidioc::VIDIOC_G_INPUT,
                (&mut index as *mut libc::c_int).cast(),
            )?;
        }
        u32::try_from(index)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "negative input index"))
    }

    /// Selects one of the video inputs reported by [`Device::enum_inputs`].
    ///
    /// Select the input before negotiating a format or starting a stream.
    /// The driver may change the current format or video standard.
    pub fn set_input(&self, index: u32) -> io::Result<()> {
        let mut index = libc::c_int::try_from(index).map_err(|_| {
            io::Error::new(io::ErrorKind::InvalidInput, "input index exceeds C int")
        })?;
        // SAFETY: S_INPUT takes a pointer to an initialized C integer.
        unsafe {
            ioctl(
                self.handle().fd(),
                vidioc::VIDIOC_S_INPUT,
                (&mut index as *mut libc::c_int).cast(),
            )
        }
    }
}
