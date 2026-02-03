use std::fs::File;
use std::io::Read;

pub fn read_urand<const N: usize>() -> Result<[u8; N], String> {
    let mut file = File::open("/dev/urandom").map_err(|_| "failed to open /dev/urandom")?;

    let mut buf = [0u8; N];
    file.read_exact(&mut buf)
        .map_err(|_| "failed to read from /dev/urandom")?;

    Ok(buf)
}
