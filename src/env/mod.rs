pub mod bandit;
pub mod grid_world;
pub mod maze;

pub trait Environment {
    type State;

    fn n_actions(&self) -> usize;
    fn reset(&mut self) -> Self::State;
    fn step(&mut self, action: usize) -> (f64, Self::State);
}