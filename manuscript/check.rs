// Finite controls for the formulas in note.tex. No external crates.
fn g(prefix: u32) -> i32 {
    let x1_is_one = (prefix & 1) == 0;
    let x2_is_one = (prefix & 2) == 0;
    i32::from(x2_is_one) - i32::from(x1_is_one)
}

fn coupling_check(p: &[f64], q: &[f64]) {
    let d = p.len();
    let r: Vec<f64> = p.iter().zip(q).map(|(a, b)| a.min(*b)).collect();
    let delta: f64 = p.iter().zip(q).map(|(a, b)| (a - b).abs()).sum::<f64>() / 2.0;
    let mut row = vec![0.0; d];
    let mut col = vec![0.0; d];
    let mut off_diagonal = 0.0;
    for i in 0..d {
        for j in 0..d {
            let k = if delta < 1e-15 {
                if i == j { q[i] } else { 0.0 }
            } else {
                (if i == j { r[i] } else { 0.0 })
                    + (p[i] - r[i]) * (q[j] - r[j]) / delta
            };
            assert!(k >= -1e-14);
            row[i] += k;
            col[j] += k;
            if i != j { off_diagonal += k; }
        }
    }
    for i in 0..d {
        assert!((row[i] - p[i]).abs() < 1e-12);
        assert!((col[i] - q[i]).abs() < 1e-12);
    }
    assert!((off_diagonal - delta).abs() < 1e-12);
    let relative_entropy: f64 = p.iter().zip(q)
        .filter(|(a, _)| **a > 0.0)
        .map(|(a, b)| a * (a / b).ln()).sum();
    assert!(relative_entropy + 1e-12 >= 2.0 * delta * delta);
}

fn compositions(left: u32, slots: usize, prefix: &mut Vec<u32>, count: &mut u64) {
    if slots == 1 {
        prefix.push(left);
        let d = prefix.len();
        let p: Vec<f64> = prefix.iter().map(|&v| v as f64 / 12.0).collect();
        let total = (d * (d + 1) / 2) as f64;
        let uniform = vec![1.0 / d as f64; d];
        let rising: Vec<f64> = (1..=d).map(|i| i as f64 / total).collect();
        let falling: Vec<f64> = rising.iter().copied().rev().collect();
        for q in [&uniform, &rising, &falling] {
            coupling_check(&p, q);
            *count += 1;
        }
        prefix.pop();
    } else {
        for x in 0..=left {
            prefix.push(x);
            compositions(left - x, slots - 1, prefix, count);
            prefix.pop();
        }
    }
}

fn main() {
    for x in 0..4 {
        for y in 0..4 {
            // Costs scaled by 4: g=(I_2-I_1)/4, r=1/2 or 1/4.
            let four_r = if x == y { 0 } else if (x & 1) != (y & 1) { 2 } else { 1 };
            assert!((g(x) - g(y)).abs() <= four_r);
        }
    }
    assert_eq!(g(0) + g(1), 1); // E_nu0 g = (g(11)+g(21))/8 = 1/8.
    println!("Binary coboundary: all 16 prefix pairs satisfy the Lipschitz bound; mean = 1/8.");

    for n in 2..=20u32 {
        let mut cost_units = 0u128;
        for word in 0..(1u32 << n) {
            // The first coordinate of the nearest support point matches word.
            for k in 2..=n {
                if word & (1u32 << (k - 1)) != 0 {
                    cost_units += 1u128 << (n - k);
                    break;
                }
            }
        }
        // Average cost is cost_units / 2^(2n). Compare to a closed geometric sum.
        let denominator = 1u128 << (2 * n);
        assert_eq!(6 * cost_units, denominator - 4);
    }
    println!("Exact cylinder enumeration: n = 2,...,20; S_n = (1 - 4^(1-n))/6.");
    println!("The geometric-series remainder is 4^(1-n)/6; its limit is zero.");

    let mut count = 0;
    for d in 2..=6 {
        compositions(12, d, &mut Vec::new(), &mut count);
    }
    println!("Coupling and Pinsker controls: {count} cases; d = 2,...,6; p_j in {{0,1/12,...,1}}.");
    println!("Each p uses three q vectors: uniform, proportional to j, proportional to d+1-j.");
    println!("Coupling residual tolerance: 1e-12; Pinsker additive tolerance: 1e-12; logarithms: f64.");

    let limit = 1.0 / (2.0 * 2.0_f64.sqrt());
    let mut previous = 0.0;
    for exponent in 2..=16 {
        let epsilon = 2.0_f64.powi(-exponent);
        let deficit = (0.5 + epsilon) * (2.0 * epsilon).ln_1p()
            + (0.5 - epsilon) * (-2.0 * epsilon).ln_1p();
        let ratio = epsilon / (2.0 * deficit.sqrt());
        assert!(ratio > previous && ratio <= limit + 1e-10);
        previous = ratio;
    }
    assert!((previous - limit).abs() < 1e-9);
    println!("Binary sharpness controls: epsilon = 2^(-m), m = 2,...,16; ratio approaches 1/(2 sqrt(2)).");
    println!("All finite controls passed. The infinite statements are proved in note.tex.");
}
