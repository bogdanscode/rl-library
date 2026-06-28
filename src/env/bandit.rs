use super::Environment;
use rand::RngExt;

pub struct MultiArmedBandit {
    bandits: usize,
    bandit_probabilities: Vec<f64>,
}

impl MultiArmedBandit {
    pub fn new(bandits: usize) -> Self {
        let mut rng = rand::rng();
        MultiArmedBandit {
            bandits: bandits,
            bandit_probabilities: (0..bandits).map(|_| rng.random_range(0.0..=1.0)).collect(),
        }
    }

    pub fn get_size(&self) -> usize {
        self.bandits
    }

}

impl Environment for MultiArmedBandit {
    type State = ();

    fn n_actions(&self) -> usize { self.bandits }

    fn reset(&mut self) -> Self::State { () }

    fn step(&mut self, action: usize) -> (f64, Self::State) {
        let mut rng = rand::rng();
        let result = rng.random_range(0.0..=1.0);

        if result <= self.bandit_probabilities[action] {
            return (1.0, ());
        }
        (0.0, ())
    }
}