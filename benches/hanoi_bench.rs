// ============================================
// TOWER OF HANOI BENCHMARK
// Measures performance for different disk counts
// ============================================

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use std::time::Duration;

// ========== TOWER OF HANOI SOLUTION ==========
// This is the recursive algorithm
fn hanoi_moves(n: u8, from: u8, to: u8, aux: u8, moves: &mut Vec<(u8, u8)>) {
    if n == 1 {
        moves.push((from, to));
    } else {
        hanoi_moves(n - 1, from, aux, to, moves);
        moves.push((from, to));
        hanoi_moves(n - 1, aux, to, from, moves);
    }
}

fn solve_hanoi(n: u8) -> (u32, Vec<(u8, u8)>) {
    let mut moves = Vec::new();
    let total_moves = (1 << n) - 1; // 2^n - 1
    hanoi_moves(n, 1, 3, 2, &mut moves);
    (total_moves as u32, moves)
}
// =============================================

// ========== BENCHMARK 1: TIME PERFORMANCE ==========
fn benchmark_hanoi_time(c: &mut Criterion) {
    let mut group = c.benchmark_group("Tower of Hanoi - Time");
    
    // Test different disk counts
    for n in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16].iter() {
        group.bench_with_input(
            BenchmarkId::new(format!("{} disks", n), n), 
            n, 
            |b, &n| {
                b.iter(|| {
                    solve_hanoi(n);
                });
            }
        );
    }
    
    group.finish();
}

// ========== BENCHMARK 2: MEMORY USAGE ==========
fn benchmark_hanoi_memory(c: &mut Criterion) {
    let mut group = c.benchmark_group("Tower of Hanoi - Memory");
    group.measurement_time(Duration::from_secs(10));
    
    for n in [5, 8, 10, 12, 14, 16].iter() {
        group.bench_with_input(
            BenchmarkId::new(format!("{} disks memory", n), n),
            n,
            |b, &n| {
                b.iter(|| {
                    let (moves_count, moves) = solve_hanoi(n);
                    // Prevent compiler from optimizing away
                    criterion::black_box(moves_count);
                    criterion::black_box(moves);
                });
            },
        );
    }
    
    group.finish();
}

// ========== BENCHMARK 3: MOVE COUNT VALIDATION ==========
fn benchmark_move_count(c: &mut Criterion) {
    let mut group = c.benchmark_group("Tower of Hanoi - Move Count Verification");
    
    for n in [1, 2, 3, 4, 5, 6, 7, 8, 9, 10].iter() {
        group.bench_with_input(
            BenchmarkId::new(format!("verify {} disks", n), n),
            n,
            |b, &n| {
                b.iter(|| {
                    let (total_moves, moves) = solve_hanoi(n);
                    assert_eq!(total_moves, (1 << n) - 1);
                    assert_eq!(moves.len() as u32, total_moves);
                });
            },
        );
    }
    
    group.finish();
}

// ========== BENCHMARK 4: COMPARISON WITH FORMULA ==========
fn benchmark_formula_comparison(c: &mut Criterion) {
    let mut group = c.benchmark_group("Tower of Hanoi - Formula vs Recursion");
    
    for n in [5, 10, 15, 16].iter() {
        // Benchmark formula only (just calculation)
        group.bench_with_input(
            BenchmarkId::new(format!("formula only n={}", n), n),
            n,
            |b, &n| {
                b.iter(|| {
                    let total = (1 << n) - 1;
                    criterion::black_box(total);
                });
            },
        );
        
        // Benchmark full recursion
        group.bench_with_input(
            BenchmarkId::new(format!("full recursion n={}", n), n),
            n,
            |b, &n| {
                b.iter(|| {
                    solve_hanoi(n);
                });
            },
        );
    }
    
    group.finish();
}

// ========== REGISTER ALL BENCHMARKS ==========
criterion_group!(
    benches, 
    benchmark_hanoi_time,
    benchmark_hanoi_memory,
    benchmark_move_count,
    benchmark_formula_comparison
);
criterion_main!(benches);
