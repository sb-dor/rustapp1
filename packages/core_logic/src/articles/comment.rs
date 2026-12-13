/// One comment, already placed in a flat, depth-first list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Comment {
    pub id: String,
    pub author: String,
    pub body: String,
    pub score: i64,
    pub created_utc: i64,
    /// 0 for top-level comments.
    pub depth: u32,
    pub stickied: bool,
    pub locked: bool,
}