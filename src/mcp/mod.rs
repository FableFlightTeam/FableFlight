//! The AI copilot's protocol: the tool catalogue both the game and the
//! `fableflight-mcp` bridge use, the small line-delimited JSON service the
//! game runs on localhost, and the approach training videos the bridge makes
//! itself (video.rs).

pub mod rpc;
pub mod tools;
pub mod video;
