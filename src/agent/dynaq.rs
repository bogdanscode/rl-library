use super::Agent;
use rand::RngExt;
use crate::env::Environment;
use std::collections::HashMap;

#[derive(Hash, Eq, PartialEq, Copy, Clone)]
pub struct InitalStateAction {
    state: (usize, usize),
    action: usize,
}

#[derive(Hash, Eq, PartialEq, Copy, Clone)]
pub struct ResultState {
    reward: u64,
    next_state: (usize, usize),
}

//
pub struct DynaQ {
    epsilon: f64,
    learning_rate: f64,
    discount: f64,
    planning_steps: usize,
    n_actions: usize,
    model: HashMap<InitalStateAction, ResultState>,
    q_table: Vec<Vec<Vec<f64>>>,
}

impl DynaQ {
    pub fn new(
        epsilon: f64, 
        learning_rate: f64,
        discount: f64,
        planning_steps: usize,
        n_actions: usize,
        q_table_x_size: usize,
        q_table_y_size: usize,
    ) -> Self {
        DynaQ {
            epsilon,
            learning_rate,
            discount,
            planning_steps,
            n_actions,
            model: HashMap::new(),
            q_table: vec![vec![vec![0.0; 4]; q_table_x_size]; q_table_y_size],
        }
    }

    fn get_max_next_q(&self, next_state_x: usize, next_state_y: usize) -> f64 {
        *self.q_table[next_state_y][next_state_x]
            .iter()
            .max_by(|a, b| a.total_cmp(b))
            .unwrap()
    }

    fn update_q_table(&mut self, state: &(usize, usize), next_state: &(usize, usize), action: usize, reward: f64) {
        let (state_x, state_y) = *state;
        let (next_state_x, next_state_y) = *next_state;
        let max_next_q = self.get_max_next_q(next_state_x, next_state_y);
        let current_q = self.q_table[state_y][state_x][action];

        let new_q = current_q + (self.learning_rate * (reward + (self.discount * max_next_q) - current_q));
        self.q_table[state_y][state_x][action] = new_q;
    }

    fn update_model(&mut self, state: &(usize, usize), next_state: &(usize, usize), action: usize, reward: f64) {
        self.model.insert(
            InitalStateAction{
                state: *state,
                action: action,
            },
            ResultState{
                reward: reward.to_bits(),
                next_state: *next_state,
            }
        );
    }

    fn plan(&mut self) {
        // Pick a random entry
        let mut rng = rand::rng();
        let keys: Vec<_> = self.model.keys().copied().collect();
        if keys.is_empty() { return; }
        let key = keys[rng.random_range(0..keys.len())];
        let entry = self.model[&key];                       //Immutable borrow while muttable borrow exists

        // Update the q table and model
        self.update_q_table(&key.state, &entry.next_state, key.action, f64::from_bits(entry.reward));
    }

}

impl Agent<(usize, usize)> for DynaQ {
    fn print_values(&self) { 
        println!("\nQ Table:");
        for (y, row) in self.q_table.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                print!("  ({},{}) {:5.2?}", x, y, cell);
            }
            println!();
        }
     }

    fn select_action(&self, state: &(usize, usize)) -> usize {
        let (state_x, state_y) = *state;
        let mut rng = rand::rng();

        // Explore
        if rng.random_range(0.0..=1.0) <= self.epsilon {
            return rng.random_range(0..self.n_actions);
        }
        
        // Exploit
        let mut max = f64::NEG_INFINITY;
        let mut tie_indexes = vec![];
        for i in 0..self.n_actions {
            let action_value = self.q_table[state_y][state_x][i];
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

    fn update(&mut self, state: &(usize, usize), next_state: &(usize, usize), action: usize, reward: f64) { 
        self.update_q_table(state, next_state, action, reward);

        self.update_model(state, next_state, action, reward);

        for _ in 0..=self.planning_steps {
            self.plan();
        }
     }

    fn reset(&mut self) { todo!() }

    fn turn_off_exploration(&mut self) { self.epsilon = 0.0; }

}