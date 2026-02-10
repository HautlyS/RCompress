pub mod compression;
pub mod config;
pub mod file_handler;
pub mod models;
pub mod video_compression;

#[cfg(test)]
mod tests;

pub use compression::CompressionEngine;
pub use config::AppConfig;
pub use file_handler::FileHandler;
pub use models::*;
pub use video_compression::{VideoCompressionEngine, VideoInfo};
