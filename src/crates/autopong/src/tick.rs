use crate::MyAppState;

impl MyAppState {
    pub fn tick(&mut self) {
        // Since target_tick_interval is 100 per second (app.rs), delta time is 0.01
        let delta_time = 0.01;
        for game in &mut self.state.games {
            game.update(delta_time);
        }
    }
}
