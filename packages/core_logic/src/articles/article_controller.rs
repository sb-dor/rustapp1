use crate::articles::Article;
use crate::articles::ArticleRepository;
use crate::error::AppError;
use crate::state::{SettleGuard, StateCell, handle};
use futures::lock::Mutex;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ArticleData {
    pub id: String,
    pub article: Option<Article>,
    pub error: Option<AppError>,
    pub loaded: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArticleState {
    Idle(ArticleData),
    Processing(ArticleData),
    Successful(ArticleData),
    Error { data: ArticleData, error: AppError },
}

impl ArticleState {
    pub fn data(&self) -> &ArticleData {
        match self {
            ArticleState::Idle(d) | ArticleState::Processing(d) | ArticleState::Successful(d) => d,
            ArticleState::Error { data, .. } => data,
        }
    }

    pub fn settled(&self) -> ArticleState {
        ArticleState::Idle(self.data().clone())
    }

    fn default() -> Self {
        ArticleState::Idle(ArticleData::default())
    }
}

pub struct ArticleController {
    repo: Rc<dyn ArticleRepository>,
    cell: StateCell<ArticleState>,
    queue: Mutex<()>,
}

impl ArticleController {
    pub fn new(repo: Rc<dyn ArticleRepository>) -> Self {
        Self {
            repo,
            cell: StateCell::new(ArticleState::default()),
            queue: Mutex::new(()),
        }
    }

    pub fn state(&self) -> ArticleState {
        self.cell.get()
    }

    pub fn subscribe(&self, listener: impl Fn(&ArticleState) + 'static) {
        self.cell.subscribe(listener);
    }

    /// Loads one article. Also the retry: call it again with the same id.
    pub async fn load(&self, id: &str) {
        let _turn = self.queue.lock().await;
        let mut data = ArticleData {
            loaded: false,
            id: id.to_owned(),
            ..ArticleData::default()
        };
        let settle = SettleGuard::new(&self.cell, ArticleState::settled);
        self.cell.set(ArticleState::Processing(data.clone()));
        match handle(self.repo.article(id)).await {
            Ok(article) => {
                data.article = Some(article);
                data.loaded = true;
                self.cell.set(ArticleState::Successful(data.clone()));
            }
            Err(error) => {
                data.error = Some(error.clone());
                data.loaded = true;
                self.cell.set(ArticleState::Error {
                    data: data.clone(),
                    error,
                });
            }
        }
        settle.done(ArticleState::Idle(data));
    }
}
