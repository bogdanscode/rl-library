use super::Environment;

pub struct Maze {
    grid: Vec<Vec<f64>>,
    state_x: usize,
    state_y: usize,
}

impl Maze {
    pub fn new() -> Self {
        Maze {
            // 0 denotes open space
            // negative integer denotes a wall/reward
            // positive integer denotes goal/reward
            // 20x20 maze. Agent starts at (0,0) top-left, goal at (19,19).
            // -1 = wall, 0 = open, 5 = goal.
            // The path requires navigating several forced bottlenecks and
            // long dead-end corridors before reaching the goal.
            grid: vec![
                //0     1     2     3     4     5     6     7     8     9    10    11    12    13    14    15    16    17    18    19
                vec![0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0], // 0
                vec![0.0,-1.0, 0.0,-1.0, 0.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0, 0.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0], // 1
                vec![0.0,-1.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0], // 2
                vec![0.0,-1.0,-1.0,-1.0,0.0,-1.0, 0.0,-1.0, 0.0,-1.0,-1.0,-1.0,-1.0,-1.0, 0.0,-1.0, 0.0,-1.0,-1.0,-1.0], // 3
                vec![0.0, -1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0], // 4
                vec![0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0], // 5
                vec![0.0, -1.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0], // 6
                vec![0.0,-1.0, 0.0,-1.0,0.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0, 0.0], // 7
                vec![0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0], // 8
                vec![0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0], // 9
                vec![0.0, 0.0, 0.0,-1.0, 0.0, -1.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0], //10
                vec![0.0,-1.0, 0.0,-1.0, 0.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,0.0,-1.0, 0.0,-1.0, 0.0], //11
                vec![0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0], //12
                vec![-1.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0], //13
                vec![0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, -1.0, 0.0, 0.0, 0.0], //14
                vec![0.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0, -1.0], //15
                vec![0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0], //16
                vec![-1.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0], //17
                vec![0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0], //18
                vec![0.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0, 5.0], //19
            ],
            state_x: 0,
            state_y: 0,
        }
    }

    fn update_state(&mut self, action: usize) -> f64 {
        let current_state = (self.state_y, self.state_x);
        let mut next_state = (self.state_y, self.state_x);
        
        // Move next state
        if action == 0 {
            next_state.1 += 1;
        }else if action == 1 {
            if current_state.1 == 0 {   //check if in grid bounds so usize doesnt overflow
                return -1.0;
            }
            next_state.1 -= 1;
        }else if action == 2 {
            next_state.0 += 1;
        }else if action == 3 {
            if current_state.0 == 0 {   //check if in grid bounds so usize doesnt overflow
                return -1.0;
            }
            next_state.0 -= 1;
        }

        // Check if in grid bounds
        if next_state.1 > self.grid[0].len() - 1 ||
                 next_state.0 > self.grid.len() - 1 {
            return -1.0;
        }

        let reward = self.grid[next_state.0][next_state.1];
        
        // Check if hit a wall
        if reward < 0.0 {
            return self.grid[next_state.0][next_state.1];
        }

        // Check if hit reward
        if reward > 0.0 {
            return self.grid[next_state.0][next_state.1];
        }

        // Landed in open space
        self.state_x = next_state.1;
        self.state_y = next_state.0;
        0.0
    }
}

impl Environment for Maze {
    type State = (usize, usize);

    fn n_actions(&self) -> usize { 4 }

    fn reset(&mut self) -> Self::State { 
        self.state_x = 0;
        self.state_y = 0;
        (self.state_x, self.state_y)
    }

    fn step(&mut self, action: usize) -> (f64, Self::State) { 
        let reward = self.update_state(action);
        return (reward, (self.state_x, self.state_y));
    }
}