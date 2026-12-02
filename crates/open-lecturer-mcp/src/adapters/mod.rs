mod claude;
mod cli_helpers;
mod codebuddy;
mod codex;
mod gemini;
mod lecturer;
mod open_lecturer;
mod opencode;
mod qwen;

pub use claude::ClaudeAdapter;
pub use codebuddy::CodeBuddyAdapter;
pub use codex::CodexAdapter;
pub use gemini::GeminiAdapter;
pub use lecturer::LecturerAdapter;
pub use open_lecturer::OpenLecturerAdapter;
pub use opencode::OpencodeAdapter;
pub use qwen::QwenAdapter;
