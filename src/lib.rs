// Make the Hanoi functions public for testing
pub fn hanoi_moves(n: u8, from: u8, to: u8, aux: u8, moves: &mut Vec<(u8, u8)>) {
    if n == 1 {
        moves.push((from, to));
    } else {
        hanoi_moves(n - 1, from, aux, to, moves);
        moves.push((from, to));
        hanoi_moves(n - 1, aux, to, from, moves);
    }
}

pub fn solve_hanoi(n: u8) -> (u32, Vec<(u8, u8)>) {
    let mut moves = Vec::new();
    let total_moves = (1 << n) - 1;
    hanoi_moves(n, 1, 3, 2, &mut moves);
    (total_moves as u32, moves)
}
