
use std::io;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{
        disable_raw_mode,
        enable_raw_mode,
        EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};

use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};

use super::{layout, state::App};

pub async fn run() -> io::Result<()> {
    enable_raw_mode()?;

    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_app(&mut terminal).await;

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> io::Result<()> {
    let mut app = App::new();

    loop {
        terminal.draw(|frame| {
            layout::render(frame, &app);
        })?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

            match key.code {
                // Quit
                KeyCode::Char('c') if ctrl => {
                    return Ok(());
                }

                // Switch focus
                KeyCode::Tab if app.current_section == 0 => {
                    app.toggle_focus();
                }

                // Scroll results down
                KeyCode::Down
                if ctrl && app.current_section == 0 =>
                    {
                        app.scroll_results_down();
                    }

                // Scroll results up
                KeyCode::Up
                if ctrl && app.current_section == 0 =>
                    {
                        app.scroll_results_up();
                    }

                // Navigate search results
                KeyCode::Down
                if app.current_section == 0 && app.results_focused =>
                    {
                        app.next_result();
                    }

                KeyCode::Up
                if app.current_section == 0 && app.results_focused =>
                    {
                        app.previous_result();
                    }

                // Navigate sidebar
                KeyCode::Up => {
                    app.previous();
                }

                KeyCode::Down => {
                    app.next();
                }

                // Search
                KeyCode::Enter if ctrl && app.current_section == 0 => {
                    app.search().await;
                }

                // Open selected search result
                KeyCode::Enter
                if app.current_section == 0 && app.results_focused =>
                    {
                        if let Some(result) =
                            app.search_results.get(app.selected_result)
                        {
                            let _ = webbrowser::open(&result.url);
                        }
                    }

                // Open selected sidebar section
                KeyCode::Enter => {
                    app.open_selected();
                }

                // Search input
                KeyCode::Char(c) if app.current_section == 0 => {
                    app.search_query.push(c);
                }

                KeyCode::Backspace if app.current_section == 0 => {
                    app.search_query.pop();
                }

                // Clear search
                KeyCode::Esc if app.current_section == 0 => {
                    app.search_query.clear();
                    app.search_results.clear();
                    app.search_error = None;
                    app.results_scroll = 0;
                    app.selected_result = 0;
                    app.results_focused = false;
                }

                _ => {}
            }
        }
    }
}
