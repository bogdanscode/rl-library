use crate::env::Environment;
use crate::env::maze::Maze;
use crate::agent::Agent;
use std::io::Write;
use std::{thread, time::Duration};

pub fn run<E, A>(env: &mut E, agent: &mut A, steps: usize)
where
    E: Environment,
    E::State: std::fmt::Debug,
    A: Agent<E::State>,
{
    let mut state = env.reset();
    let mut rewards = 0;
    for _ in 0..steps {
        let action = agent.select_action(&state);
        let actions = ["→", "←", "↓", "↑"];
        let (reward, next_state) = env.step(action);
        //println!("\n\n\nState: {:?} | Action: {} | Reward: {:.1} | Next: {:?}", state, actions[action], reward, next_state);
        agent.update(&state, &next_state, action, reward);
        state = next_state;
        //agent.print_values();
        if reward > 0.0 {
            state = env.reset();
            rewards += 1;
        }
    }
    println!("{}", rewards);

}

/// Render the agent moving through the maze as simple ASCII, one frame per step.
///
/// Legend: `A` = agent, `G` = goal, `#` = wall, `.` = open space.
/// Set `delay_ms` to 0 for an instant dump, or e.g. 200 to animate.
pub fn watch<A>(maze: &mut Maze, agent: &mut A, steps: usize, delay_ms: u64)
where
    A: Agent<(usize, usize)>,
{
    // Mirror of the layout in Maze::new() (the grid field is private),
    // used only to draw walls/goal/open cells. The agent's position comes
    // from the live environment state.
    let layout: [[f64; 20]; 20] = [
        [ 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0,  0.0],
        [ 0.0,-1.0, 0.0,-1.0, 0.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0, 0.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0, -1.0],
        [ 0.0,-1.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0, -1.0],
        [ 0.0,-1.0,-1.0,-1.0,0.0,-1.0, 0.0,-1.0, 0.0,-1.0,-1.0,-1.0,-1.0,-1.0, 0.0,-1.0, 0.0,-1.0,-1.0, -1.0],
        [ 0.0, -1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0,  0.0],
        [ 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,  0.0],
        [ 0.0, -1.0, 0.0,-1.0, 0.0,0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0,  0.0],
        [ 0.0,-1.0, 0.0,-1.0,0.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,  0.0],
        [ 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0,  0.0],
        [ 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0,  0.0],
        [ 0.0, 0.0, 0.0,-1.0, 0.0,-1.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0,  0.0],
        [ 0.0,-1.0, 0.0,-1.0, 0.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,0.0,-1.0, 0.0,-1.0,  0.0],
        [ 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,  0.0],
        [-1.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0,  0.0],
        [ 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, -1.0, 0.0, 0.0,  0.0],
        [ 0.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0, -1.0],
        [ 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,  0.0],
        [-1.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0,  0.0],
        [ 0.0, 0.0, 0.0,-1.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0, 0.0, 0.0, 0.0,-1.0,  0.0],
        [ 0.0,-1.0, 0.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,-1.0,-1.0, 0.0,-1.0,  5.0],
    ];

    agent.turn_off_exploration();

    let mut state = maze.reset();
    for step in 0..steps {
        let action = agent.select_action(&state);
        let actions = ["→", "←", "↓", "↑"];
        let (reward, next_state) = maze.step(action);

        // Clear screen and move cursor home, then draw the frame.
        print!("\x1B[2J\x1B[H");
        println!( 
            "f\nStep {} | Action: {} | Reward: {:.1}\n",
            step + 1,
            actions[action],
            reward
        );
        for (y, row) in layout.iter().enumerate() {
            for (x, &cell) in row.iter().enumerate() {
                let glyph = if (x, y) == next_state {
                    'A'
                } else if cell > 0.0 {
                    'G'
                } else if cell < 0.0 {
                    '#'
                } else {
                    '.'
                };
                print!(" {}", glyph);
            }
            println!();
        }
        std::io::stdout().flush().ok();

        agent.update(&state, &next_state, action, reward);
        state = next_state;

        if reward > 0.0 {
            println!("\nReached the goal! Resetting.");
            state = maze.reset();
        }
        if delay_ms > 0 {
            thread::sleep(Duration::from_millis(delay_ms));
        }
    }
}
