//! Server entry: connects the database and cache, runs migrations, then serves the app.

mod app;
mod auth;
mod cache;
mod config;
mod db;
mod mail;
mod modules;

fn main() {
    app::Bootstrap::new(modules::modules()).run();
}
