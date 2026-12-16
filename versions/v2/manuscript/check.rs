// Exact integer costs. Call one has zero rent, so an optimum skips its reset.
#[derive(Clone, Copy)]
enum Rule {
    Threshold,
    DropAware,
    Guarded,
}

fn costs(a: &[i64], k: i64, rule: Rule) -> (i64, i64) {
    let (mut h, mut acc, mut total) = (0, 0, 0);
    let (mut crossed, mut fell) = (false, false);
    for (i, &x) in a.iter().enumerate() {
        h += x;
        total += h;
        acc += h;
        let drop = i > 0 && x < a[i - 1];
        let extra = match rule {
            Rule::Threshold => false,
            Rule::DropAware => drop,
            Rule::Guarded => drop && crossed && !fell,
        };
        fell |= drop;
        crossed |= acc >= k;
        if acc >= k || extra {
            total += k;
            h = 0;
            acc = 0;
        }
    }
    (total, total - a.iter().sum::<i64>() + h)
}

fn cost(a: &[i64], k: i64, rule: Rule) -> i64 { costs(a,k,rule).0 }

// dp[j] is the least primed cost ending with a reset on visible call j.
fn prime_optimum(a: &[i64], k: i64) -> i64 {
    let mut dp = vec![i64::MAX; a.len()+1]; dp[0]=0;
    for j in 1..=a.len() {
        let mut rent=0;
        for i in (0..j).rev() {
            rent += (j-i-1) as i64 * a[i];
            dp[j]=dp[j].min(dp[i]+rent+k);
        }
    }
    let mut best=dp[a.len()]; let mut rent=0;
    for i in (0..a.len()).rev() {
        rent += (a.len()-i) as i64 * a[i];
        best=best.min(dp[i]+rent);
    }
    best
}

// Partition the visible calls into intervals. Each internal boundary costs k.
fn optimum(a: &[i64], k: i64) -> i64 {
    let mut dp = vec![i64::MAX; a.len() + 1];
    dp[0] = 0;
    for j in 1..=a.len() {
        let mut rent = 0;
        for i in (0..j).rev() {
            rent += (j - i) as i64 * a[i];
            let price = if i == 0 { 0 } else { k };
            dp[j] = dp[j].min(dp[i] + price + rent);
        }
    }
    dp[a.len()]
}

fn runs(a: &[i64]) -> i64 {
    i64::from(!a.is_empty()) + a.windows(2).filter(|p| p[0] != p[1]).count() as i64
}

fn main() {
    use Rule::*;
    let mut exact = 0u64;
    let mut two = 0u64;
    let mut approximate = 0u64;
    let mut approximate_monotone = 0u64;
    let grid = [0, 1, 2, 3, 6, 7];
    for n in 0..=7 {
        for mut code in 0..grid.len().pow(n) {
            let a: Vec<i64> = (0..n)
                .map(|_| {
                    let x = grid[code % grid.len()];
                    code /= grid.len();
                    x
                })
                .collect();
            let p = runs(&a);
            for k in [1, 3, 6, 10] {
                let opt = optimum(&a, k);
                let g = cost(&a, k, Guarded);
                let d = cost(&a, k, DropAware);
                let t = cost(&a, k, Threshold);
                assert!(opt <= g && opt <= d && opt <= t);
                assert!(g <= 3 * opt);
                assert!(d <= opt + p * k);
                let prime_opt=prime_optimum(&a,k);
                let d_prime=costs(&a,k,DropAware).1;
                assert!(prime_opt<=d_prime && d_prime<=prime_opt+p*k);
                if a.windows(2).all(|w| w[0] <= w[1]) {
                    assert_eq!(t, d);
                }
                if p <= 2 {
                    assert!(g <= opt + 2 * k);
                    two += 1;
                }
                exact += 1;
            }
        }
    }
    // All pairs (0,0) and q_i in {1,2,3}, q_i <= a_i <= 2q_i.
    let pairs: Vec<_> = std::iter::once((0, 0)).chain((1..=3)
        .flat_map(|q| (q..=2 * q).map(move |x| (q, x)))
        ).collect();
    for n in 1..=6 {
        for mut code in 0..pairs.len().pow(n) {
            let (q, a): (Vec<i64>, Vec<i64>) = (0..n)
                .map(|_| {
                    let pair = pairs[code % pairs.len()];
                    code /= pairs.len();
                    pair
                })
                .unzip();
            let p = runs(&q);
            // Use the smallest possible stretch, max_i a_i/q_i.
            let (b, c) = q.iter().zip(&a).fold(
                (1, 1),
                |(b, c), (&y, &x)| {
                    if x * c > b * y {
                        (x, y)
                    } else {
                        (b, c)
                    }
                },
            );
            for k in [3, 6, 10, 20] {
                assert!(c * cost(&a, k, Threshold) <= b * (optimum(&a, k) + (2 * p - 1) * k));
                if q.windows(2).all(|w| w[0] <= w[1]) {
                    assert!(c * cost(&a, k, Threshold) <= b * (optimum(&a, k) + p * k));
                    approximate_monotone += 1;
                }
                approximate += 1;
            }
        }
    }
    println!("Exact sessions with price {exact}, including at most two runs {two}");
    println!("Approximate pairs with price {approximate}");
    println!("Approximate nondecreasing baselines with price {approximate_monotone}");

    // Scale the decreasing sharpness family to exact integral increments.
    let mut sharpness = 0u64;
    for p in 1..=8 {
        for m in [2i64, 3, 4, 8, 16, 32, 64, 128] {
            let k = m * (m + 1) * (1 << p);
            let x = 2 * k / (m * (m + 1));
            let mut a = vec![x; m as usize];
            for j in 1..p { a.push(x / (1 << j)); }
            let never: i64 = a.iter().enumerate().map(|(i, &v)| (a.len()-i) as i64 * v).sum();
            let d = cost(&a, k, DropAware);
            let tail: i64 = (1..p).map(|j| x / (1 << j)).sum();
            assert_eq!(runs(&a), p);
            assert_eq!(d, (p + 1) * k + tail);
            let error: i64 = (p - 1) * m * x + (1..p).map(|j| (p - j - 1) * x / (1 << j)).sum::<i64>();
            assert_eq!(d-never, p*k-error);
            assert!(d-optimum(&a, k) <= p*k);
            sharpness += 1;
        }
    }
    println!("Decreasing sharpness families {sharpness}");
}
