#[test]
fn test_hanoi_n1() {
    let (moves_count, moves) = hanoi_benchmark_project::solve_hanoi(1);
    assert_eq!(moves_count, 1);
    assert_eq!(moves, vec![(1, 3)]);
}

#[test]
fn test_hanoi_n2() {
    let (moves_count, moves) = hanoi_benchmark_project::solve_hanoi(2);
    assert_eq!(moves_count, 3);
    assert_eq!(moves, vec![(1, 2), (1, 3), (2, 3)]);
}

// You need to make solve_hanoi public in lib.rs
