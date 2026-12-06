use super::provider::SearchProvider;
use super::results::SearchResult;
use super::error::SearchError;

pub async fn discover(
    provider: &impl SearchProvider,
    query: &str,
) -> Result<Vec<SearchResult>, SearchError> {
    provider.search(query).await
}