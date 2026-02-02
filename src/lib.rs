use std::fs::File;
use std::io::Read;

pub fn rand_f64() -> Result<f64, String> {
    let file = File::open("/dev/urandom");
    if file.is_err() {
        return Err("failed to open /dev/urandom".to_string());
    }
    let mut file = file.unwrap();

    let mut buf = [0u8; 8];
    file.read_exact(&mut buf)
        .expect("failed to read randomness");

    let bits = u64::from_ne_bytes(buf);

    // Convert random bits into a float in [0.0, 1.0)
    let mantissa = bits >> 11; // keep top 53 bits
    Ok((mantissa as f64) / ((1u64 << 53) as f64))
}

pub fn rand_range_f64(min: f64, max: f64) -> Result<f64, String> {
    let num = rand_f64()?;
    Ok(min + num * (max - min))
}

pub fn rand_f32() -> Result<f32, String> {
    let file = File::open("/dev/urandom");
    if file.is_err() {
        return Err("failed to open /dev/urandom".to_string());
    }
    let mut file = file.unwrap();

    let mut buf = [0u8; 4];
    file.read_exact(&mut buf)
        .expect("failed to read randomness");

    let bits = u32::from_ne_bytes(buf);

    // Convert random bits into a float in [0.0, 1.0)
    let mantissa = bits >> 9; // keep top 23 bits
    Ok((mantissa as f32) / ((1u32 << 23) as f32))
}

pub fn rand_range_f32(min: f32, max: f32) -> Result<f32, String> {
    let num = rand_f32()?;
    Ok(min + num * (max - min))
}
