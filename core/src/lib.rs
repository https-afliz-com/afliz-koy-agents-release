//! KOY Agents Core: the logic that decides what an agent may do, what waits for you, and what it learns from your
//! reviews. It is plain logic over [`model::World`]: no files, no keychain, no network. The host (an app, a server, a
//! test) calls the model, fetches pages and carries out actions; see [`driver`] for the smallest one.

pub mod assistant;
pub mod browser;
pub mod chat;
pub mod connectors;
pub mod driver;
pub mod health;
pub mod learning;
pub mod model;
pub mod privacy;
pub mod provider;
pub mod questions;
pub mod runtime;
pub mod samples;
pub mod sandbox;
pub mod screen;
pub mod seed;
pub mod workflows;
