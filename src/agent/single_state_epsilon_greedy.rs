use super::Agent;
use rand::RngExt;

pub struct SingleStateEpsilonGreedy {
    epsilon: f64,
    n_actions: usize,
    steps: f64,
    action_values: Vec<f64>,
    action_frequency: Vec<f64>, //number of times each action has been taken
}

impl SingleStateEpsilonGreedy {
    pub fn new(epsilon: f64, n_actions: usize) -> Self { 
        let _rng = rand::rng();
        SingleStateEpsilonGreedy {
            epsilon: epsilon,
            n_actions: n_actions,
            steps: 0.0,
            action_values: (0..n_actions).map(|_| 0.0).collect(),
            action_frequency: (0..n_actions).map(|_| 0.0).collect(),
        }
     }

     pub fn get_epsilon(&self) -> f64 {
        self.epsilon
     }

     fn get_action_values(&self) -> &Vec<f64> {
        &self.action_values
     }
}

impl Agent<()> for SingleStateEpsilonGreedy {

    fn print_values(&self) {
        println!("Agent Action Values:\n {:#?}", self.action_values);
     }

    fn select_action(&self, _state: &()) -> usize {
        let mut rng = rand::rng();
        if rng.random_range(0.0..=1.0) <= self.epsilon {
            // explore
            return rng.random_range(0..self.n_actions);
        }
        // exploit
        let best = self.action_values.iter().enumerate().
            max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).
            map(|(i, _)| i).unwrap();

        best
     }

    fn update(&mut self, _state: &(), _next_state: &(), action: usize, reward: f64) {
        self.action_frequency[action] += 1.0;
        let updated_reward_estimate = self.action_values[action] + (1.0/self.action_frequency[action]) * (reward - self.action_values[action]);
        self.action_values[action] = updated_reward_estimate;
    }

    fn reset(&mut self) { todo!() }

    fn turn_off_exploration(&mut self) { todo!() }

}