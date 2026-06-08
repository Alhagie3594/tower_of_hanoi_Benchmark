use hanoi_benchmark_project::solve_hanoi;

fn main() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let n: u8 = input.trim().parse().unwrap();
    
    let (total_moves, moves) = solve_hanoi(n);
    println!("{}", total_moves);
    for (from, to) in moves {
        println!("{} {}", from, to);
    }
}
