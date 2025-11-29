use super::{ExportViewModel, viewmodel::ExportStatus};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph},
    Frame,
};

pub fn render(vm: &mut ExportViewModel, frame: &mut Frame) {
    let area = frame.area();

    let footer = Line::from(vec![
        " Back".white(),
        " <Esc/←/h> ".bold().cyan(),
        " | ".dark_gray(),
        " Export".white(),
        " <Enter> ".bold().green(),
    ])
    .centered();

    let main_block = Block::bordered()
        .title(" EXPORT TO CSV ")
        .title_bottom(footer)
        .style(Style::default().fg(Color::White))
        .border_style(Style::default().fg(Color::Yellow))
        .padding(Padding::new(1, 1, 0, 0));

    frame.render_widget(main_block.clone(), area);
    let inner = main_block.inner(area);

    // Split into sections
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // File path input
            Constraint::Length(3), // Status message
            Constraint::Min(0),    // Instructions
        ])
        .split(inner);

    // Render file path input
    render_file_path_input(vm, frame, chunks[0]);

    // Render status
    render_status(vm, frame, chunks[1]);

    // Render instructions
    render_instructions(frame, chunks[2]);
}

fn render_file_path_input(vm: &ExportViewModel, frame: &mut Frame, area: ratatui::layout::Rect) {
    let input_text = format!("> {}_", vm.file_path);

    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .title(" FILE PATH ")
        .padding(Padding::horizontal(1));

    frame.render_widget(
        Paragraph::new(input_text)
            .style(Style::default().fg(Color::Cyan))
            .block(input_block),
        area,
    );
}

fn render_status(vm: &ExportViewModel, frame: &mut Frame, area: ratatui::layout::Rect) {
    let (text, color) = match &vm.status {
        ExportStatus::Ready => ("Ready to export".to_string(), Color::White),
        ExportStatus::Exporting => ("Exporting...".to_string(), Color::Yellow),
        ExportStatus::Success(msg) => (msg.clone(), Color::Green),
        ExportStatus::Error(msg) => (msg.clone(), Color::Red),
    };

    let status_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" STATUS ")
        .padding(Padding::horizontal(1));

    frame.render_widget(
        Paragraph::new(text)
            .style(Style::default().fg(color))
            .block(status_block),
        area,
    );
}

fn render_instructions(frame: &mut Frame, area: ratatui::layout::Rect) {
    let instructions = vec![
        Line::from(vec![
            Span::styled("Instructions:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("1. Enter the "),
            Span::styled("file path", Style::default().fg(Color::Cyan)),
            Span::raw(" where you want to save the CSV file"),
        ]),
        Line::from(vec![
            Span::raw("2. Press "),
            Span::styled("Enter", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw(" to export all transactions from all accounts"),
        ]),
        Line::from(vec![
            Span::raw("3. The CSV will contain: "),
            Span::styled("Account, Date, Amount", Style::default().fg(Color::Cyan)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Example:", Style::default().fg(Color::Yellow)),
            Span::raw(" /Users/username/exports/transactions.csv"),
        ]),
    ];

    let instructions_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" HELP ")
        .padding(Padding::new(1, 1, 1, 1));

    frame.render_widget(
        Paragraph::new(instructions)
            .style(Style::default().fg(Color::White))
            .block(instructions_block),
        area,
    );
}
