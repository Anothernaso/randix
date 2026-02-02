use std::fs::File;
use std::io::Read;

pub fn random_f64() -> Result<f64, String> {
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
