#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod macros;

pub mod animation;

pub mod spacing;
pub mod style;
pub use iced_md3_theme as theme;
pub mod widget;
