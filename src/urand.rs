use std::fs::File;
use std::io::Read;

/// Reads `N` bytes from `/dev/urandom`.
///
/// This function returns a fixed-size array whose length is determined
/// by the const generic parameter `N`.
///
/// # Errors
///
/// Returns `Err` if `/dev/urandom` cannot be opened or if reading from it fails.
///
/// # Examples
///
/// ```rust
/// let buf = randix::read_urand::<4>().unwrap();
/// assert_eq!(buf.len(), 4);
/// ```
pub fn read_urand<const N: usize>() -> Result<[u8; N], String> {
    let mut file = File::open("/dev/urandom").map_err(|_| "failed to open /dev/urandom")?;

    let mut buf = [0u8; N];
    file.read_exact(&mut buf)
        .map_err(|_| "failed to read from /dev/urandom")?;

    Ok(buf)
}
