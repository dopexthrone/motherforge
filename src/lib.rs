//! MotherForge — Enterprise-Grade Agent-System Compiler
//!
//! MotherForge transforms YAML specifications into complete, validated,
//! and deterministic agent-system packs targeting multiple AI engines.

pub mod audit;
pub mod cli;
pub mod commands;
pub mod compiler;
pub mod domain;
pub mod emitters;
pub mod graph;
pub mod ir;
pub mod self_host;
pub mod storage;
pub mod tui;
pub mod validators;
