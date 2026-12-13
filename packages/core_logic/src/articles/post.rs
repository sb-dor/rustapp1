/// A post as shown in the feed and at the top of an article.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Post {
    pub id: String,
    pub title: String,
    pub author: String,
    /// Markdown body (Reddit `selftext`), already unescaped (`raw_json=1`).
    pub selftext: String,
    pub subreddit: String,
    pub permalink: String,
    pub score: i64,
    pub num_comments: u32,
    pub created_utc: i64,
    pub over_18: bool,
    pub spoiler: bool,
    pub stickied: bool,
}
