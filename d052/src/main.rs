use crate::utils::env::load_env;

mod db;
mod models;
mod repositories;
mod schema;
mod utils;
mod services;
mod dtos;
mod controllers;

fn main() {
    load_env();
}
