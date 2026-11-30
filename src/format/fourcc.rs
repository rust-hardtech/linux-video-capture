use std::{fmt, str};

#[derive(Debug, Default, Copy, Clone, Eq)]
/// Four character code representing a pixelformat
pub struct FourCC {
    pub repr: [u8; 4],
}

impl FourCC {
    #[allow(clippy::trivially_copy_pass_by_ref)]
    /// Returns a pixelformat as four character code
    ///
    /// # Arguments
    ///
    /// * `repr` - Four characters as raw bytes
    ///
    /// # Example
    ///
    /// ```
    /// use linux_video_capture::format::FourCC;
    /// let fourcc = FourCC::new(b"YUYV");
    /// ```
    pub fn new(repr: &[u8; 4]) -> FourCC {
        FourCC { repr: *repr }
    }

    /// Interprets the raw four character code as UTF-8.
    ///
    /// Use [`Display`](fmt::Display) to label formats with the V4L2 big-endian flag.
    ///
    /// # Example
    ///
    /// ```
    /// use linux_video_capture::format::FourCC;
    /// let fourcc = FourCC::new(b"YUYV");
    /// let str = fourcc.str().unwrap();
    /// ```
    pub fn str(&self) -> Result<&str, str::Utf8Error> {
        str::from_utf8(&self.repr)
    }
}

impl fmt::Display for FourCC {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Ok(code) = self.str() {
            return f.write_str(code);
        }

        // V4L2 stores the big-endian flag in bit 31 of the raw FourCC.
        const BIG_ENDIAN_BIT: u8 = 0x80;
        let mut repr = self.repr;
        if repr[3] & BIG_ENDIAN_BIT != 0 {
            repr[3] &= !BIG_ENDIAN_BIT;
            if let Ok(code) = str::from_utf8(&repr) {
                return write!(f, "{code}-BE");
            }
        }
        Ok(())
    }
}

impl PartialEq for FourCC {
    fn eq(&self, other: &FourCC) -> bool {
        self.repr.iter().zip(other.repr.iter()).all(|(a, b)| a == b)
    }
}

impl From<u32> for FourCC {
    fn from(code: u32) -> Self {
        FourCC::new(&code.to_le_bytes())
    }
}

impl From<FourCC> for u32 {
    fn from(fourcc: FourCC) -> Self {
        Self::from_le_bytes(fourcc.repr)
    }
}

#[cfg(test)]
mod tests {
    use super::FourCC;

    #[test]
    fn displays_big_endian_fourcc_with_suffix() {
        let fourcc = FourCC::from(0xa036_3159);
        assert_eq!(fourcc.to_string(), "Y16 -BE");
        assert_eq!(u32::from(fourcc), 0xa036_3159);
        assert!(fourcc.str().is_err());
    }

    #[test]
    fn displays_unflagged_fourcc_as_written() {
        assert_eq!(FourCC::new(b"Y16 ").to_string(), "Y16 ");
        assert_eq!(FourCC::new(b"YUYV").to_string(), "YUYV");
    }
}
