use crate::crawl::crawler::{self, CrawledPage};
use crate::discover::{
    bing::Bing,
    results::SearchResult,
    search::discover,
};

pub struct App {
    pub selected: usize,
    pub current_section: usize,

    pub search_query: String,
    pub search_results: Vec<SearchResult>,
    pub is_searching: bool,
    pub search_error: Option<String>,

    pub results_scroll: u16,
    pub selected_result: usize,
    pub results_focused: bool,

    pub is_crawling: bool,
    pub crawl_result: Option<CrawledPage>,
    pub crawl_error: Option<String>,
}

impl App {
    pub fn new() -> Self {
        Self {
            selected: 0,
            current_section: 0,

            search_query: String::new(),
            search_results: Vec::new(),
            is_searching: false,
            search_error: None,

            results_scroll: 0,
            selected_result: 0,
            results_focused: false,

            is_crawling: false,
            crawl_result: None,
            crawl_error: None,
        }
    }

    pub fn next(&mut self) {
        self.selected = (self.selected + 1) % 6;
    }

    pub fn previous(&mut self) {
        self.selected = (self.selected + 5) % 6;
    }

    pub fn open_selected(&mut self) {
        self.current_section = self.selected;
        self.results_focused = false;
    }

    pub fn toggle_focus(&mut self) {
        if !self.search_results.is_empty() {
            self.results_focused = !self.results_focused;
        }
    }

    pub fn next_result(&mut self) {
        if self.selected_result + 1 < self.search_results.len() {
            self.selected_result += 1;
        }
    }

    pub fn previous_result(&mut self) {
        self.selected_result = self.selected_result.saturating_sub(1);
    }

    pub fn scroll_results_down(&mut self) {
        self.results_scroll = self.results_scroll.saturating_add(8);
    }

    pub fn scroll_results_up(&mut self) {
        self.results_scroll = self.results_scroll.saturating_sub(8);
    }

    pub async fn crawl_selected_result(&mut self) {
        let Some(result) = self.search_results.get(self.selected_result) else {
            self.crawl_error = Some("Select a search result first.".to_string());
            return;
        };

        let url = result.url.clone();

        self.current_section = 1;
        self.selected = 1;
        self.results_focused = false;
        self.is_crawling = true;
        self.crawl_error = None;
        self.crawl_result = None;

        match crawler::crawl(&url).await {
            Ok(page) => self.crawl_result = Some(page),
            Err(error) => self.crawl_error = Some(error),
        }

        self.is_crawling = false;
    }

    pub async fn search(&mut self) {
        if self.search_query.trim().is_empty() {
            self.search_error = Some("Search query is empty.".to_string());
            return;
        }

        self.is_searching = true;
        self.search_error = None;
        self.search_results.clear();
        self.results_scroll = 0;
        self.selected_result = 0;
        self.results_focused = false;

        let provider = Bing::new();

        match discover(&provider, &self.search_query).await {
            Ok(results) => {
                if results.is_empty() {
                    self.search_error = Some("Bing returned no results.".to_string());
                } else {
                    self.search_results = results;
                    self.results_focused = true;
                }
            }
            Err(error) => {
                self.search_error = Some(error.to_string());
            }
        }

        self.is_searching = false;
    }
}