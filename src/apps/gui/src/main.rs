mod app;
mod appearance;
mod backup;
mod fonts;
mod notifications;
mod preset;
mod shell;
mod startup;
mod wallpaper;
mod windows;

use app::App;
use relm4::RelmApp;

fn main() {
    let app = RelmApp::new("com.yrv.linome");
    app.run::<App>(());
}
