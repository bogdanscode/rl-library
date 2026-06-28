pub mod single_state_epsilon_greedy;
pub mod multi_state_epsilon_greedy;
pub mod dynaq;

pub trait Agent<S> {
    fn print_values(&self);
    fn select_action(&self, state: &S) -> usize;
    fn update(&mut self, state: &S, next_state: &S, action: usize, reward: f64);
    fn reset(&mut self);
    fn turn_off_exploration(&mut self);
}