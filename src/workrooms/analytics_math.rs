/// Minimal linear congruential RNG — no external crates needed.
pub struct Lcg(u64);

impl Lcg {
    pub fn new(seed: u64) -> Self { Self(seed | 1) }
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) * (1.0 / (1u64 << 53) as f64)
    }
}

/// Laplace sample via inverse CDF.  u ~ Uniform(0, 1).
pub fn laplace_inv(u: f64, mu: f64, b: f64) -> f64 {
    let v = u - 0.5;
    mu - b * v.signum() * (1.0 - 2.0 * v.abs()).max(1e-12).ln()
}

/// Laplace probability density function.
pub fn laplace_pdf(x: f64, mu: f64, b: f64) -> f64 {
    (-(x - mu).abs() / b).exp() / (2.0 * b)
}

/// Run Monte Carlo simulation.
/// Returns `n_paths` cumulative P&L paths, each of length `n_steps + 1`.
pub fn run_mc(n_paths: usize, n_steps: usize, mu: f64, b: f64) -> Vec<Vec<f64>> {
    let mut rng = Lcg::new(42);
    (0..n_paths).map(|_| {
        let mut pnl = 0.0_f64;
        let mut path = vec![0.0];
        for _ in 0..n_steps {
            pnl += laplace_inv(rng.next(), mu, b);
            path.push(pnl);
        }
        path
    }).collect()
}

/// Histogram: returns (bin_centre, count) for `n_bins` equal-width bins.
pub fn histogram(data: &[f64], n_bins: usize) -> Vec<(f64, f64)> {
    if data.is_empty() { return vec![]; }
    let min = data.iter().cloned().fold(f64::INFINITY,     f64::min);
    let max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let w   = (max - min).max(1e-9) / n_bins as f64;
    let mut counts = vec![0u32; n_bins];
    for &x in data { counts[(((x - min) / w).floor() as usize).min(n_bins - 1)] += 1; }
    counts.iter().enumerate().map(|(i, &c)| (min + (i as f64 + 0.5) * w, c as f64)).collect()
}

/// Pearson correlation coefficient between two equal-length slices.
pub fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len()) as f64;
    if n < 2.0 { return 0.0; }
    let ma = a.iter().sum::<f64>() / n;
    let mb = b.iter().sum::<f64>() / n;
    let cov = a.iter().zip(b).map(|(&x, &y)| (x - ma) * (y - mb)).sum::<f64>() / n;
    let sa  = (a.iter().map(|&x| (x - ma).powi(2)).sum::<f64>() / n).sqrt();
    let sb  = (b.iter().map(|&x| (x - mb).powi(2)).sum::<f64>() / n).sqrt();
    if sa < 1e-12 || sb < 1e-12 { 0.0 } else { (cov / (sa * sb)).clamp(-1.0, 1.0) }
}

/// Synthetic daily returns seeded by symbol name, correlated via a shared market factor.
pub fn synth_returns(symbol: &str, n: usize, market: &[f64]) -> Vec<f64> {
    let seed = symbol.bytes().fold(1u64, |a, b| a.wrapping_mul(31).wrapping_add(b as u64));
    let mut rng = Lcg::new(seed);
    let beta = 0.3 + rng.next() * 0.7;
    (0..n).map(|i| beta * market[i] + (1.0 - beta) * laplace_inv(rng.next(), 0.0, 1.0)).collect()
}

/// Percentile (0.0 – 1.0) of a dataset.
pub fn percentile(data: &[f64], p: f64) -> f64 {
    if data.is_empty() { return 0.0; }
    let mut s = data.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    s[((p * s.len() as f64) as usize).min(s.len() - 1)]
}
