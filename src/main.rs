mod app;
mod grid;
mod patterns;
mod renderer;

use std::io;

use app::App;

fn main() -> io::Result<()> {
    let mut app = App::new()?;
    app.run()
}
