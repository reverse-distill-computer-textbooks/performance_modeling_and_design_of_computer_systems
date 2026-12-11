//! Single-class, product-form MVA for single servers plus a delay center.
#[derive(Debug)]
pub struct Point {
    pub throughput: f64,
    pub response: f64,
    pub occupancies: Vec<f64>,
}

pub fn mva(population: usize, think: f64, demands: &[f64]) -> Result<Point, &'static str> {
    if !think.is_finite() || think < 0.0 {
        return Err("think time must be finite and nonnegative");
    }
    if demands.is_empty() || demands.iter().any(|&d| !d.is_finite() || d <= 0.0) {
        return Err("provide positive finite service demands");
    }
    let mut q = vec![0.0; demands.len()];
    let mut residence = q.clone();
    let (mut x, mut response) = (0.0, demands.iter().sum());
    for n in 1..=population {
        for ((r, &d), &seen) in residence.iter_mut().zip(demands).zip(&q) {
            *r = d * (1.0 + seen);
        }
        response = residence.iter().sum();
        x = n as f64 / (think + response);
        for (count, r) in q.iter_mut().zip(&residence) {
            *count = x * r;
        }
    }
    Ok(Point { throughput: x, response, occupancies: q })
}

fn main() {
    println!("jobs  cycles/s  response-s  cpu-jobs  disk-jobs");
    for n in [1, 2, 4, 8, 16] {
        let p = mva(n, 4.0, &[2.0, 1.0]).unwrap();
        println!("{n:4}  {:8.6}  {:10.6}  {:8.6}  {:9.6}", p.throughput, p.response,
                 p.occupancies[0], p.occupancies[1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) { assert!((a - b).abs() < 1e-10, "{a} != {b}"); }

    // Enumerate all occupancies; the delay center gets the remaining jobs.
    fn full_product_form(n: usize, z: f64, ds: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let mut normalizer = 0.0;
        let mut weighted = vec![0.0; ds.len()];
        let mut busy = weighted.clone();
        for encoded in 0..(n + 1).pow(ds.len() as u32) {
            let mut digits = encoded;
            let mut counts = vec![0; ds.len()];
            for c in &mut counts { *c = digits % (n + 1); digits /= n + 1; }
            let at_servers: usize = counts.iter().sum();
            if at_servers > n { continue; }
            let mut weight = 1.0;
            // z^k/k! at the infinite-server think center.
            for k in 1..=n-at_servers { weight *= z / k as f64; }
            for (&d, &c) in ds.iter().zip(&counts) { weight *= d.powi(c as i32); }
            normalizer += weight;
            for (i, c) in counts.into_iter().enumerate() {
                weighted[i] += weight * c as f64;
                if c > 0 { busy[i] += weight; }
            }
        }
        for i in 0..ds.len() {
            weighted[i] /= normalizer;
            busy[i] /= normalizer * ds[i];
        }
        (weighted, busy)
    }

    #[test]
    fn grid_against_full_product_form() {
        let options = [0.25, 1.0, 3.0];
        for m in 1..=3 {
            for code in 0..3usize.pow(m) {
                let ds = (0..m).map(|i| options[(code / 3usize.pow(i)) % 3])
                    .collect::<Vec<_>>();
                for z in [0.0, 0.5, 4.0, 12.0] {
                    for n in 0..=8 {
                        let p = mva(n, z, &ds).unwrap();
                        let (mean, x) = full_product_form(n, z, &ds);
                        for (i, &d) in ds.iter().enumerate() {
                            close(p.occupancies[i], mean[i]);
                            close(p.throughput, x[i]);
                            assert!(p.throughput * d <= 1.0 + 1e-12);
                        }
                        close(n as f64, p.occupancies.iter().sum::<f64>() + z*p.throughput);
                        close(n as f64, p.throughput * (p.response + z));
                    }
                }
            }
        }
    }

    #[test]
    fn invalid() {
        assert!(mva(1, -1.0, &[1.0]).is_err());
        assert!(mva(1, 0.0, &[]).is_err());
        assert!(mva(1, 0.0, &[0.0]).is_err());
        assert!(mva(1, 0.0, &[f64::INFINITY]).is_err());
        assert!(mva(1, f64::NAN, &[1.0]).is_err());
    }
}
