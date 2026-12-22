//! The samples of docs/getting-started that run as tests or declare items that
//! Laravel Rust discovers, which the pages include by region.

// The samples keep the reader's private items, which no test calls.
#![allow(dead_code)]

use app::models;

mod beside_laravel_php;
mod how_it_works;
mod tutorial;
mod tutorial_orders;
mod tutorial_ship;
