//! Exact back-door adjustment for a finite binary structural causal model.
const D: u64 = 4;
type Table = [[[u64; 2]; 2]; 2];

fn observed(m: [u64; 7]) -> Table {
    let mut counts = [[[0; 2]; 2]; 2];
    for u in 0..D {
        for v in 0..D {
            for w in 0..D {
                let z = usize::from(u < m[0]);
                let x = usize::from(v < m[1 + z]);
                counts[z][x][usize::from(w < m[3 + 2*z + x])] += 1;
            }
        }
    }
    counts
}

fn adjust(counts: &Table, x: usize) -> Option<(u64, u64)> {
    let (mut n, mut d) = (0, 1);
    for row in counts {
        let total: u64 = row.iter().flatten().sum();
        let cell: u64 = row[x].iter().sum();
        if total == 0 { continue; }
        if cell == 0 { return None; }
        (n, d) = (n*cell*D.pow(3) + total*row[x][1]*d, d*cell*D.pow(3));
    }
    Some((n, d))
}

fn intervene(m: [u64; 7], x: usize) -> (u64, u64) {
    let mut hits = 0;
    // Replace the X equation and omit the unused treatment noise.
    for u in 0..D {
        for w in 0..D {
            let z = usize::from(u < m[0]);
            hits += u64::from(w < m[3 + 2*z + x]);
        }
    }
    (hits, D.pow(2))
}

fn naive(counts: &Table, x: usize) -> (u64, u64) {
    (counts.iter().map(|row| row[x][1]).sum(),
     counts.iter().flat_map(|row| row[x]).sum())
}

fn test() {
    let mut checked = 0;
    for r in 1..D { for a in 1..D { for b in 1..D {
        for y00 in 0..=D { for y01 in 0..=D { for y10 in 0..=D { for y11 in 0..=D {
            let m = [r, a, b, y00, y01, y10, y11];
            let table = observed(m);
            for x in 0..2 {
                let (n, d) = adjust(&table, x).unwrap();
                let (p, q) = intervene(m, x);
                assert_eq!(n*q, p*d);
                checked += 1;
            }
        } } } }
    } } }
    let m = [2, 0, 3, 0, 1, 3, 4];
    assert_eq!(adjust(&observed(m), 1), None);
    assert_eq!(intervene(m, 1), (10, 16));
    println!("{checked} exact comparisons passed; positivity failure detected");
}

fn main() {
    if std::env::args().any(|arg| arg == "--test") { test(); return; }
    let m = [2, 1, 3, 0, 1, 3, 4];
    let table = observed(m);
    for x in 0..2 {
        let (a, b) = naive(&table, x);
        let (c, d) = adjust(&table, x).unwrap();
        let (e, f) = intervene(m, x);
        println!("x={x}: observed={:.6}, adjusted={:.6}, do={:.6}",
                 a as f64 / b as f64, c as f64 / d as f64, e as f64 / f as f64);
    }
}
