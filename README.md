### **A minimal random number generator for Rust.**
I created this crate because I was tired of using 3rd-party crates for RNG.

#### **Examples:**

```rust
fn main() {
    let random_f64 = randix::rand_f64().unwrap();
    let random_f32 = randix::rand_f32().unwrap();
    
    let random_f64_in_range = randix::rand_range_f64(1., 10.).unwrap();
    let random_f32_in_range = randix::rand_range_f32(1., 10.).unwrap();
}
```
