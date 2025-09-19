use rand::Rng;
use std::cell::RefCell;

thread_local! {
    static RNG: RefCell<rand::rngs::ThreadRng> = RefCell::new(rand::thread_rng());
}

/// Генерация случайного числа в диапазоне [from, to]
pub fn random_in_range(from: i32, to: i32) -> i32 {
    RNG.with(|rng| rng.borrow_mut().gen_range(from..=to))
}
