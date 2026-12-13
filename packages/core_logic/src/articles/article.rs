use crate::articles::Comment;
use crate::articles::Post;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Article {
    pub post: Post,
    pub comments: Vec<Comment>,
    /// Total number of comments hidden behind "more" stubs.
    pub hidden_replies: u32,
}
