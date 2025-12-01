use aes::Aes128;
use ctr::cipher::{KeyIvInit, StreamCipher};
use rand::{thread_rng, RngCore};
use std::env;
use std::time::Instant;

/// Type alias for AES-128 in CTR mode with a 128-bit big-endian counter.
type Aes128Ctr = ctr::Ctr128BE<Aes128>;

fn main() {
    let mut args = env::args().skip(1);
    let megabytes = args
        .next()
        .and_then(|arg| arg.parse::<usize>().ok())
        .unwrap_or(256);
    let runs = args
        .next()
        .and_then(|arg| arg.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(10);

    let total_bytes = megabytes * 1024 * 1024;

    let mut rng = thread_rng();

    let mut key = [0u8; 16];
    let mut iv = [0u8; 16];
    rng.fill_bytes(&mut key);
    rng.fill_bytes(&mut iv);

    // Small working buffer reused repeatedly to reduce cache footprint and allocation.
    let mut buffer = vec![0u8; 8 * 1024];
    rng.fill_bytes(&mut buffer);

    // Warm up once to avoid including initial setup costs.
    Aes128Ctr::new(&key.into(), &iv.into()).apply_keystream(&mut buffer);

    // Reuse the same cipher (and evolving counter) across the entire run.
    let mut cipher = Aes128Ctr::new(&key.into(), &iv.into());

    let mut throughputs = Vec::with_capacity(runs);
    println!("AES-128-CTR | {} MiB | {} runs", megabytes, runs);
    for i in 0..runs {
        let start = Instant::now();
        let mut processed = 0usize;

        while processed < total_bytes {
            let chunk_end = (processed + buffer.len()).min(total_bytes);
            let len = chunk_end - processed;
            // Only process the used portion of the buffer on the last iteration.
            cipher.apply_keystream(&mut buffer[..len]);
            processed += len;
        }

        let elapsed = start.elapsed();

        let seconds = elapsed.as_secs_f64();
        let mb_per_sec = (total_bytes as f64 / (1024.0 * 1024.0)) / seconds;
        let gbps = (total_bytes as f64 * 8.0) / seconds / 1_000_000_000.0;
        throughputs.push(mb_per_sec);

        println!(
            "Run {:>2}: {:.4} s | {:.2} MiB/s ({:.2} Gbps)",
            i + 1,
            seconds,
            mb_per_sec,
            gbps
        );
    }

    let avg = throughputs.iter().sum::<f64>() / throughputs.len() as f64;
    let min = throughputs.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = throughputs.iter().cloned().fold(0.0, f64::max);
    let median = {
        let mut s = throughputs.clone();
        s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mid = s.len() / 2;
        if s.len() % 2 == 0 {
            (s[mid - 1] + s[mid]) / 2.0
        } else {
            s[mid]
        }
    };
    println!(
        "Avg: {:.2} MiB/s | Median: {:.2} | Min: {:.2} | Max: {:.2}",
        avg, median, min, max
    );
}
