use super::HomeViewModel;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, List, Padding, Paragraph},
    Frame,
};

pub fn render(vm: &HomeViewModel, frame: &mut Frame, app_data: &crate::context::AppData) {
    let area = frame.area();

    // Main container
    let main_block = Block::bordered()
        .title(" HOME ")
        .title_bottom(Line::from(vec![" Quit".white(), " <q> ".bold().magenta()]).centered())
        .style(Style::default().fg(Color::White));

    frame.render_widget(main_block.clone(), area);
    let inner = main_block.inner(area);

    // Check if there are notifications
    let notification_count = app_data.notifications.len();
    let (main_area, banner_area) = if notification_count > 0 {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(0)])
            .split(inner);
        (chunks[1], Some(chunks[0]))
    } else {
        (inner, None)
    };

    // Render notification banner if present
    if let Some(banner_area) = banner_area {
        render_notification_banner(notification_count, frame, banner_area);
    }

    // Split main area into left (menu) and right (history) panels
    let panels = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(75), Constraint::Percentage(25)])
        .split(main_area);

    render_menu(vm, frame, panels[0]);
    render_history(app_data, frame, panels[1]);
}

fn render_notification_banner(count: usize, frame: &mut Frame, area: ratatui::layout::Rect) {
    let text = if count == 1 {
        " ⚠ 1 ACCOUNT NEEDS ATTENTION "
    } else {
        &format!(" ⚠ {} ACCOUNTS NEED ATTENTION ", count)
    };

    let banner = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Magenta))
        .style(Style::default().fg(Color::Magenta));

    frame.render_widget(
        Paragraph::new(text)
            .style(Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD))
            .block(banner)
            .centered(),
        area,
    );
}

fn render_menu(vm: &HomeViewModel, frame: &mut Frame, area: ratatui::layout::Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .title(" MENU ")
        .padding(Padding::new(2, 2, 1, 1));

    let items: Vec<_> = vm.items.iter().map(|s| s.as_str()).collect();

    let list = List::new(items)
        .block(block)
        .style(Style::default().fg(Color::White))
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    frame.render_stateful_widget(list, area, &mut vm.state.clone());
}

fn render_history(app_data: &crate::context::AppData, frame: &mut Frame, area: ratatui::layout::Rect) {
    let history_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" HISTORY ")
        .padding(Padding::new(1, 1, 1, 1));

    if app_data.history.is_empty() {
        frame.render_widget(
            Paragraph::new("No mutations yet")
                .style(Style::default().fg(Color::DarkGray))
                .block(history_block),
            area,
        );
    } else {
        // Get recent mutations (up to what fits in the panel)
        let recent_mutations = app_data.history.recent(50);

        let lines: Vec<Line> = recent_mutations
            .iter()
            .map(|mutation| {
                let formatted = mutation.format();
                if formatted.contains("Added") {
                    Line::from(Span::styled(formatted, Style::default().fg(Color::Green)))
                } else if formatted.contains("Deleted") {
                    Line::from(Span::styled(formatted, Style::default().fg(Color::Red)))
                } else {
                    Line::from(Span::styled(formatted, Style::default().fg(Color::White)))
                }
            })
            .collect();

        let paragraph = Paragraph::new(lines)
            .block(history_block)
            .style(Style::default().fg(Color::White))
            .wrap(ratatui::widgets::Wrap { trim: false });

        frame.render_widget(paragraph, area);
    }
}
