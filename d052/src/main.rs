use crate::utils::env::load_env;

mod utils;
mod models;
mod db;
mod schema;
mod repositories;

fn main() {
    load_env();

}
