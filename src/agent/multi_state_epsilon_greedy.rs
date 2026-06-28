use super::Agent;
use rand::RngExt;
use crate::env::Environment;


pub struct MultiStateEpsilonGreedy {
    epsilon: f64,
    learning_rate: f64,
    discount: f64,
    n_actions: usize,
    state_values: Vec<Vec<f64>>,
    action_values: Vec<Vec<Vec<f64>>>,
    action_frequency: Vec<Vec<Vec<f64>>>,
}

impl MultiStateEpsilonGreedy {
    pub fn new(epsilon: f64, learning_rate: f64, discount: f64, n_actions: usize) -> Self { 
        MultiStateEpsilonGreedy {
            epsilon: epsilon,
            learning_rate: learning_rate,
            discount: discount,
            n_actions: n_actions,
            state_values: vec![vec![0.0; 5]; 5],
            action_values: vec![vec![vec![0.0; 4]; 5]; 5],
            action_frequency: vec![vec![vec![0.0; 4]; 5]; 5],
        }
     }

     pub fn get_epsilon(&self) -> f64 {
        self.epsilon
     }

}

impl Agent<(usize, usize)> for MultiStateEpsilonGreedy {

    fn print_values(&self) {
        println!("\nAction Values:");
        for (y, row) in self.action_values.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                print!("  ({},{}) {:5.2?}", x, y, cell);
            }
            println!();
        }
        println!("\nState Values:");
        for row in &self.state_values {
            println!("  {:5.2?}", row);
        }
    }

    fn select_action(&self, state: &(usize, usize)) -> usize {
        let (state_x, state_y) = *state;
        let mut rng = rand::rng();

        // Explore
        if rng.random_range(0.0..=1.0) <= 0.1 {
            return rng.random_range(0..self.n_actions);
        }
        
        // Exploit
        let mut max = f64::NEG_INFINITY;
        let mut tie_indexes = vec![];
        for i in 0..self.n_actions {
            let action_value = self.action_values[state_y][state_x][i];
            if action_value > max {
                max = action_value;
                tie_indexes.clear();
                tie_indexes.push(i);        // first max value pushed into tie_indexes
            }else if action_value == max {
                tie_indexes.push(i);
            }
        }

        // Break ties
        let ties = tie_indexes.len();
        if ties > 1 {
            let tie_breaker = rng.random_range(0..ties);
            return tie_indexes[tie_breaker];
        }

        // if no ties, return only value pushed to into tie_indexes
        tie_indexes[0]      
     }

    // Updates state and action values
    fn update(&mut self, state: &(usize, usize), next_state: &(usize, usize), action: usize, reward: f64) {
        let (state_x, state_y) = *state;
        let (next_state_x, next_state_y) = *next_state;

        // Update state value
        let current_state_value = self.state_values[state_y][state_x];
        let next_state_value = self.state_values[next_state_y][next_state_x];

        let new_state_value = current_state_value + (self.learning_rate * (reward + self.discount * next_state_value - current_state_value));
        self.state_values[state_y][state_x] = new_state_value;

        // Update action value
        let current_action_value = self.action_values[state_y][state_x][action];
        let new_action_value = current_action_value + (self.learning_rate * (reward + self.discount * next_state_value - current_action_value));
        self.action_values[state_y][state_x][action] = new_action_value;
     }

    fn reset(&mut self) { todo!() }

    fn turn_off_exploration(&mut self) { todo!() }
}

impl MultiStateEpsilonGreedy {
    /// Read-only access to the state-value grid `[y][x]` for the visual runner.
    pub fn state_values(&self) -> &Vec<Vec<f64>> {
        &self.state_values
    }
}