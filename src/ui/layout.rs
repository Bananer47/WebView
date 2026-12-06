use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{
        Block, Borders, List, ListItem, ListState, Paragraph, Wrap,
    },
};

use super::state::App;

const SECTIONS: [&str; 6] = [
    "Discover",
    "Crawl",
    "Scrape",
    "Summarize",
    "Review",
    "Export",
];

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    let header = Paragraph::new("WEBVIEW")
        .style(
            Style::default()
                .fg(Color::Rgb(190, 120, 255))
                .add_modifier(Modifier::BOLD),
        )
        .block(
            Block::default()
                .borders(Borders::BOTTOM)
                .border_style(Style::default().fg(Color::Rgb(90, 50, 130))),
        );

    frame.render_widget(header, main_layout[0]);

    let content_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(22),
            Constraint::Min(0),
        ])
        .split(main_layout[1]);

    let items: Vec<ListItem> = SECTIONS
        .iter()
        .map(|section| ListItem::new(format!("  {}", section)))
        .collect();

    let mut list_state = ListState::default();
    list_state.select(Some(app.selected));

    let sidebar = List::new(items)
        .block(
            Block::default()
                .title(" NAVIGATION ")
                .borders(Borders::RIGHT)
                .border_style(Style::default().fg(Color::Rgb(90, 50, 130))),
        )
        .highlight_style(
            Style::default()
                .fg(Color::Rgb(210, 160, 255))
                .bg(Color::Rgb(45, 30, 60))
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("  > ");

    frame.render_stateful_widget(sidebar, content_layout[0], &mut list_state);

    match app.current_section {
        0 => render_discover(frame, content_layout[1], app),
        1 => render_crawl(frame, content_layout[1], app),
        2 => render_scrape(frame, content_layout[1], app),
        _ => {
            let active_section = SECTIONS[app.current_section];

            let workspace = Paragraph::new(format!(
                "\n\n       {} workspace\n\n       This section is coming soon.",
                active_section
            ))
                .style(Style::default().fg(Color::Gray))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(Color::DarkGray))
                        .title(format!(" {} ", active_section)),
                );

            frame.render_widget(workspace, content_layout[1]);
        }
    }

    let status = Paragraph::new(
        " WEBVIEW  |  Up/Down Navigate  |  Tab Focus Results  |  C Crawl  |  S Scrape  |  Ctrl+Up/Down Scroll  |  PgUp/PgDn Jump  |  Ctrl+Enter Search  |  Enter Open  |  Esc Clear  |  Ctrl+C Quit",
    )
        .style(Style::default().fg(Color::Rgb(170, 130, 210)));

    frame.render_widget(status, main_layout[2]);
}

fn render_discover(
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    app: &App,
) {
    let discover_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
        ])
        .split(area);

    let search = Paragraph::new(format!(" {}_", app.search_query))
        .style(Style::default().fg(Color::White))
        .block(
            Block::default()
                .title(" Search the web (Ctrl + Enter) ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(150, 90, 210))),
        );

    frame.render_widget(search, discover_layout[0]);

    let result_area = discover_layout[1];

    if app.is_searching {
        let loading = Paragraph::new("Searching the web...")
            .style(Style::default().fg(Color::Rgb(190, 120, 255)))
            .block(
                Block::default()
                    .title(" Results ")
                    .borders(Borders::ALL),
            );

        frame.render_widget(loading, result_area);
        return;
    }

    if let Some(error) = &app.search_error {
        let error_widget = Paragraph::new(error.as_str())
            .style(Style::default().fg(Color::Red))
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .title(" Search Error ")
                    .borders(Borders::ALL),
            );

        frame.render_widget(error_widget, result_area);
        return;
    }

    if app.search_results.is_empty() {
        let empty = Paragraph::new(
            "\n  Enter a research topic above.\n\n  Press Ctrl + Enter to search the web.",
        )
            .style(Style::default().fg(Color::Gray))
            .block(
                Block::default()
                    .title(" Results ")
                    .borders(Borders::ALL),
            );

        frame.render_widget(empty, result_area);
        return;
    }

    let mut lines = Vec::new();

    for (index, result) in app.search_results.iter().enumerate() {
        let selected = app.results_focused && index == app.selected_result;

        let background = if selected {
            Color::Rgb(45, 30, 60)
        } else {
            Color::Reset
        };

        let title_style = Style::default()
            .fg(Color::Rgb(210, 160, 255))
            .add_modifier(Modifier::BOLD)
            .bg(background);

        let url_style = Style::default()
            .fg(Color::Cyan)
            .bg(background);

        let description_style = Style::default()
            .fg(Color::Gray)
            .bg(background);

        let marker = if selected { "> " } else { "  " };

        lines.push(Line::from(vec![Span::styled(
            format!("{}{}. {}", marker, index + 1, result.title),
            title_style,
        )]));

        lines.push(Line::from(vec![Span::styled(
            format!("    {}", result.url),
            url_style,
        )]));

        lines.push(Line::from(vec![Span::styled(
            format!("    {}", result.description),
            description_style,
        )]));

        lines.push(Line::from(""));
    }

    let results = Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: true })
        .scroll((app.results_scroll, 0))
        .block(
            Block::default()
                .title(format!(
                    " Search Results ({}/10) {}",
                    app.search_results.len(),
                    if app.results_focused {
                        "| RESULTS FOCUSED"
                    } else {
                        "| TAB TO SELECT"
                    }
                ))
                .borders(Borders::ALL),
        );

    frame.render_widget(results, result_area);
}

fn render_crawl(
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    app: &App,
) {
    if app.is_crawling {
        let loading = Paragraph::new("Fetching page and extracting links...")
            .style(Style::default().fg(Color::Rgb(190, 120, 255)))
            .block(
                Block::default()
                    .title(" Crawl ")
                    .borders(Borders::ALL),
            );

        frame.render_widget(loading, area);
        return;
    }

    if let Some(error) = &app.crawl_error {
        let error_widget = Paragraph::new(error.as_str())
            .style(Style::default().fg(Color::Red))
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .title(" Crawl Error ")
                    .borders(Borders::ALL),
            );

        frame.render_widget(error_widget, area);
        return;
    }

    let Some(page) = &app.crawl_result else {
        let empty = Paragraph::new(
            "No page crawled yet.\n\nIn Discover, focus a search result and press C.",
        )
            .style(Style::default().fg(Color::Gray))
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .title(" Crawl ")
                    .borders(Borders::ALL),
            );

        frame.render_widget(empty, area);
        return;
    };

    let mut lines = vec![
        Line::from(Span::styled(
            page.title.as_str(),
            Style::default()
                .fg(Color::Rgb(210, 160, 255))
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(page.url.as_str()),
        Line::from(""),
        Line::from(format!("Discovered links ({})", page.links.len())),
        Line::from(""),
    ];

    for (index, link) in page.links.iter().enumerate() {
        lines.push(Line::from(Span::styled(
            format!("{:>3}. {}", index + 1, link.url),
            Style::default().fg(Color::Rgb(190, 120, 255)),
        )));

        lines.push(Line::from(Span::styled(
            format!("     found on: {}", link.found_on),
            Style::default().fg(Color::Green),
        )));
    }

    let content = Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: true })
        .scroll((app.crawl_scroll, 0))
        .block(
            Block::default()
                .title(" Crawl ")
                .borders(Borders::ALL),
        );

    frame.render_widget(content, area);
}

fn render_scrape(
    frame: &mut Frame,
    area: ratatui::layout::Rect,
    app: &App,
) {
    if app.is_scraping {
        let loading = Paragraph::new(
            "Scraping discovered pages... this may take a while.",
        )
            .style(Style::default().fg(Color::Rgb(190, 120, 255)))
            .block(
                Block::default()
                    .title(" Scrape ")
                    .borders(Borders::ALL),
            );

        frame.render_widget(loading, area);
        return;
    }

    if let Some(error) = &app.scrape_error {
        let error_widget = Paragraph::new(error.as_str())
            .style(Style::default().fg(Color::Red))
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .title(" Scrape Error ")
                    .borders(Borders::ALL),
            );

        frame.render_widget(error_widget, area);
        return;
    }

    let Some(report) = &app.scrape_result else {
        let empty = Paragraph::new(
            "No information scraped yet.\n\nIn Crawl, press S to scrape the starting page and discovered links.",
        )
            .style(Style::default().fg(Color::Gray))
            .wrap(Wrap { trim: true })
            .block(
                Block::default()
                    .title(" Scrape ")
                    .borders(Borders::ALL),
            );

        frame.render_widget(empty, area);
        return;
    };

    let mut lines = vec![
        Line::from(Span::styled(
            format!(
                "Pages scraped: {} / {}  |  Failed or skipped: {}",
                report.pages.len(),
                report.total,
                report.failed
            ),
            Style::default()
                .fg(Color::Rgb(190, 120, 255))
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];

    for page in &report.pages {
        lines.push(Line::from(Span::styled(
            format!("Page {}: {}", page.number, page.title),
            Style::default()
                .fg(Color::Rgb(210, 160, 255))
                .add_modifier(Modifier::BOLD),
        )));

        lines.push(Line::from(Span::styled(
            format!("  URL: {}", page.url),
            Style::default().fg(Color::Cyan),
        )));

        if let Some(source) = &page.found_on {
            lines.push(Line::from(Span::styled(
                format!("  Found on: {}", source),
                Style::default().fg(Color::Green),
            )));
        }

        if let Some(description) = &page.description {
            lines.push(Line::from(format!("  Description: {}", description)));
        }

        if !page.headings.is_empty() {
            lines.push(Line::from(Span::styled(
                "  Headings:",
                Style::default().add_modifier(Modifier::BOLD),
            )));

            lines.extend(
                page.headings
                    .iter()
                    .map(|heading| Line::from(format!("    • {}", heading))),
            );
        }

        if !page.text.is_empty() {
            lines.push(Line::from(Span::styled(
                "  Page text:",
                Style::default().add_modifier(Modifier::BOLD),
            )));
            lines.push(Line::from(format!("    {}", page.text)));
        }

        lines.push(Line::from(""));
    }

    let content = Paragraph::new(Text::from(lines))
        .wrap(Wrap { trim: true })
        .scroll((app.scrape_scroll, 0))
        .block(
            Block::default()
                .title(" Scraped Information ")
                .borders(Borders::ALL),
        );

    frame.render_widget(content, area);
}