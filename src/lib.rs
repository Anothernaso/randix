pub mod urand;
pub use urand::read_urand;

/// This function returns a random `f64` with a value between `0.0` and `1.0` (exclusive)
/// by reading `8` bytes from `/dev/urandom`.
///
/// # Errors
///
/// Returns `Err` if reading from `/dev/urandom` fails.
///
/// # Examples
///
/// ```rust
/// randix::rand_f64().unwrap();
/// ```
///
pub fn rand_f64() -> Result<f64, String> {
    let buf = read_urand::<8>()?;

    let bits = u64::from_ne_bytes(buf);

    // Convert random bits into a float in [0.0, 1.0)
    let mantissa = bits >> 11; // keep top 53 bits
    Ok((mantissa as f64) / ((1u64 << 53) as f64))
}

/// This function returns a random `f64` with a value between `min` and `max` (exclusive)
/// by reading `8` bytes from `/dev/urandom` and scaling it by the provided range.
///
/// # Errors
///
/// Returns `Err` if reading from `/dev/urandom` fails.
///
/// # Examples
///
/// ```rust
/// let min = 1f64;
/// let max = 10f64;
///
/// let num = randix::rand_range_f64(min, max).unwrap();
///
/// assert!(num >= min && num < max);
/// ```
///
pub fn rand_range_f64(min: f64, max: f64) -> Result<f64, String> {
    let num = rand_f64()?;
    Ok(min + num * (max - min))
}

/// This function returns a random `f32` with a value between `0.0` and `1.0` (exclusive)
/// by reading `4` bytes from `/dev/urandom`.
///
/// # Errors
///
/// Returns `Err` if reading from `/dev/urandom` fails.
///
/// # Examples
///
/// ```rust
/// randix::rand_f32().unwrap();
/// ```
///
pub fn rand_f32() -> Result<f32, String> {
    let buf = read_urand::<4>()?;

    let bits = u32::from_ne_bytes(buf);

    // Convert random bits into a float in [0.0, 1.0)
    let mantissa = bits >> 9; // keep top 23 bits
    Ok((mantissa as f32) / ((1u32 << 23) as f32))
}

/// This function returns a random `f32` with a value between `min` and `max` (exclusive)
/// by reading `4` bytes from `/dev/urandom` and scaling it by the provided range.
///
/// # Errors
///
/// Returns `Err` if reading from `/dev/urandom` fails.
///
/// # Examples
///
/// ```rust
/// let min = 1f32;
/// let max = 10f32;
///
/// let num = randix::rand_range_f32(min, max).unwrap();
///
/// assert!(num >= min && num < max);
/// ```
///
pub fn rand_range_f32(min: f32, max: f32) -> Result<f32, String> {
    let num = rand_f32()?;
    Ok(min + num * (max - min))
}
