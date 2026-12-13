use crate::articles::{ArticleController, ArticleRepositoryImpl};
use crate::reddit::RedditApi;
use std::rc::Rc;

#[derive(Clone)]
pub struct Dependencies {
    pub article: Rc<ArticleController>,
}

impl Dependencies {
    pub fn new(api: Rc<dyn RedditApi>) -> Self {
        let article = Rc::new(ArticleRepositoryImpl::new(api));
        Self {
            article: Rc::new(ArticleController::new(article)),
        }
    }
}
