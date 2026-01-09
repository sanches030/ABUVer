fn n_elements<T>(a: &[T]) -> usize {
    match a {
        [] => 0,              
        [_first, rest @ ..] => 1 + n_elements(rest),
    }
}

fn main() {
    let v = vec![10, 20, 30, 40];
    println!("Number of elements: :) {}", n_elements(&v));
}

