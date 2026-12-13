//! The models the whole app shares. Raw JSON is read in `reddit::parse` and never leaks:
//! everything above it sees only these types.

use crate::articles::Post;

/// Sorting of a subreddit feed. Reddit endpoint name = `as_path()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SortMode {
    #[default]
    New,
    Top,
    Controversial,
    Hot,
}

impl SortMode {
    pub const ALL: [SortMode; 4] = [
        SortMode::New,
        SortMode::Top,
        SortMode::Controversial,
        SortMode::Hot,
    ];

    pub fn as_path(self) -> &'static str {
        match self {
            SortMode::New => "new",
            SortMode::Top => "top",
            SortMode::Controversial => "controversial",
            SortMode::Hot => "hot",
        }
    }
}

/// One page of the feed. `after` is Reddit's cursor; `None` means the end.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FeedPage {
    pub posts: Vec<Post>,
    pub after: Option<String>,
}
