use std::time::Instant;

fn main() {
    let n: u64 = 50_000_000;

    // Тест 1: сумма арифметической прогрессии (чистые вычисления)
    let start = Instant::now();
    let mut sum: u64 = 0;
    for i in 0..n {
        sum = sum.wrapping_add(i);
    }
    let t1 = start.elapsed();

    // Тест 2: подсчёт простых чисел (алгоритм Эратосфена)
    let limit = 5_000_000usize;
    let start = Instant::now();
    let mut sieve = vec![true; limit + 1];
    sieve[0] = false;
    if limit >= 1 { sieve[1] = false; }
    let mut i = 2usize;
    while i * i <= limit {
        if sieve[i] {
            let mut j = i * i;
            while j <= limit {
                sieve[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    let primes: Vec<usize> = (0..=limit).filter(|&x| sieve[x]).collect();
    let t2 = start.elapsed();

    // Тест 3: сортировка 10 млн чисел
    let mut data: Vec<u32> = (0..10_000_000u32).rev().collect();
    let start = Instant::now();
    data.sort_unstable();
    let t3 = start.elapsed();

    println!("Тест 1 (сумма {} итераций): {:.3} мс", n, t1.as_secs_f64() * 1000.0);
    println!("Тест 2 (решето до {}): {:.1} мс, найдено {} простых", limit, t2.as_secs_f64() * 1000.0, primes.len());
    println!("Тест 3 (сортировка 10 млн): {:.1} мс", t3.as_secs_f64() * 1000.0);
}