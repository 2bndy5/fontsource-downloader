#![doc = include_str!("../README.md")]
#![doc(
    html_favicon_url = "https://raw.githubusercontent.com/lsdocs/fontsource-downloader/main/docs/_static/favicon.ico"
)]
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/lsdocs/fontsource-downloader/main/docs/_static/logo.png"
)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

pub mod error;

mod client;
pub use client::FontSourceClient;

pub(crate) mod caching;
pub use caching::{FamilyCacheInfo, FontListCacheInfo, VariableCacheInfo};

pub(crate) mod responses;
pub use responses::{FontSourceFamily, FontSourceVariable, VariableAxis};

pub(crate) mod query;
pub use query::{FontFileType, FontQuery, QueryBuilder, Weight};
