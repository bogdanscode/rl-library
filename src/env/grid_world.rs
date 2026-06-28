use super::Environment;

pub struct GridWorld {
    grid: Vec<Vec<f64>>,
    state_x: usize,
    state_y: usize,
}

impl GridWorld {
    pub fn new() -> Self {
        GridWorld {
            grid: vec![
                vec![0.0 , 10.0 , 0.0 , 5.0, 0.0],
                vec![0.0, 0.0, 0.0, 0.0, 0.0],
                vec![0.0, 0.0, 0.0, 0.0, 0.0],
                vec![0.0, 0.0, 0.0, 0.0, 0.0],
                vec![0.0, 0.0, 0.0, 0.0, 0.0]
            ],
            state_x: 0,
            state_y: 0,
        }
    }

    fn update_state(&mut self, action: usize) -> f64 {
        if action == 0 {
            if self.state_x < self.grid[0].len() - 1 {
                self.state_x += 1;
                return 0.0;
            }
            return -1.0;
        } else if action == 1 {
            if self.state_x > 0 {
                self.state_x -= 1;
                return 0.0;
            }
            return -1.0;
        } else if action == 2 {
            if self.state_y < self.grid.len() - 1 {
                self.state_y += 1;
                return 0.0;
            }
            return -1.0;
        } else {
            if self.state_y > 0 {
                self.state_y -= 1;
                return 0.0;
            }
            return -1.0;
        }
    }
}

impl Environment for GridWorld {
    type State = (usize, usize);

    fn n_actions(&self) -> usize { 4 }

    fn reset(&mut self) -> Self::State { 
        self.state_x = 0;
        self.state_y = 0;
        (self.state_y, self.state_x)
     }

    // Provides reward if agent steps on reward square
    fn step(&mut self, action: usize) -> (f64, Self::State) { 
        // Update state
        let mut reward = self.update_state(action);

        // If on reward sqaure A, teleport agent 3 paces down
        if self.state_x == 1 && self.state_y == 0 {
            self.state_x = 1;
            self.state_y = 4;
            reward = 10.0;
        }    

        // If on reward square B, teleport agent 2 paces right
        if self.state_x == 3 && self.state_y == 0 {
            self.state_x = 3;
            self.state_y = 2;
            reward = 5.0;
        }  

        // Return reward and state
        return (reward, (self.state_x, self.state_y));
     }
}