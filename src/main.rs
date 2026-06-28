//use rl_library::env::grid_world::GridWorld;
use rl_library::env::maze::Maze;
//use rl_library::agent::multi_state_epsilon_greedy::MultiStateEpsilonGreedy;
use rl_library::agent::dynaq::DynaQ;
use rl_library::runner::{run, watch};

fn main() {
    let mut maze = Maze::new();
    let mut agent = DynaQ::new(0.1, 0.1, 0.9, 5, 4, 20, 20);

    // Train the agent.
    run(&mut maze, &mut agent, 100000);

    // Watch the trained agent walk the maze (200ms per frame).
    watch(&mut maze, &mut agent, 500, 200);
}
