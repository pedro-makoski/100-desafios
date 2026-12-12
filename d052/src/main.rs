use crate::utils::env::load_env;

mod db;
mod models;
mod repositories;
mod schema;
mod utils;

fn main() {
    load_env();
}
