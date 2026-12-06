use super::results::SearchResult;
use super::error::SearchError;

pub trait SearchProvider {
    async fn search(
        &self,
        query: &str,
    ) -> Result<Vec<SearchResult>, SearchError>;
}