use super::ImportViewModel;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph, Wrap},
    Frame,
};

pub fn render(vm: &ImportViewModel, frame: &mut Frame) {
    let area = frame.area();

    // Main container
    let main_block = Block::bordered()
        .title(" IMPORT FROM CSV ")
        .title_bottom(
            Line::from(vec![
                " Back".white(),
                " <Esc> ".bold().cyan(),
                " | ".dark_gray(),
                " Import".white(),
                " <Enter> ".bold().green(),
            ])
            .centered(),
        )
        .style(Style::default().fg(Color::White));

    frame.render_widget(main_block.clone(), area);
    let inner = main_block.inner(area);

    // Calculate layout based on whether there's a result
    let has_result = vm.import_result.is_some();

    let constraints = if has_result {
        vec![
            Constraint::Length(5),  // File path input
            Constraint::Min(10),     // Result display
            Constraint::Length(12), // Instructions
        ]
    } else {
        vec![
            Constraint::Length(5),  // File path input
            Constraint::Min(10),    // Instructions (larger when no result)
        ]
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(inner);

    // File path input
    render_file_path_input(vm, frame, chunks[0]);

    // Result display or instructions
    if has_result {
        render_import_result(vm, frame, chunks[1]);
        render_instructions(frame, chunks[2]);
    } else {
        render_instructions(frame, chunks[1]);
    }
}

fn render_file_path_input(vm: &ImportViewModel, frame: &mut Frame, area: Rect) {
    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .title(" FILE PATH ")
        .padding(Padding::horizontal(1));

    let input_text = format!("> {}_", vm.file_path_input);

    frame.render_widget(
        Paragraph::new(input_text).block(input_block),
        area,
    );
}

fn render_import_result(vm: &ImportViewModel, frame: &mut Frame, area: Rect) {
    if let Some(result) = &vm.import_result {
        match result {
            Ok(messages) => {
                let lines: Vec<Line> = messages
                    .iter()
                    .enumerate()
                    .map(|(i, msg)| {
                        let color = if i == 0 {
                            // First line is the summary
                            if msg.contains("Successfully") {
                                Color::Green
                            } else {
                                Color::Yellow
                            }
                        } else if msg.contains("error") || msg.contains("Error") || msg.contains("Line") {
                            Color::Red
                        } else if msg.contains("skipping") || msg.contains("already exists") {
                            Color::Yellow
                        } else {
                            Color::White
                        };

                        Line::from(Span::styled(msg.clone(), Style::default().fg(color)))
                    })
                    .collect();

                let result_block = Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Green))
                    .title(" IMPORT RESULT ")
                    .padding(Padding::new(1, 1, 1, 1));

                frame.render_widget(
                    Paragraph::new(lines)
                        .block(result_block)
                        .wrap(Wrap { trim: false }),
                    area,
                );
            }
            Err(error) => {
                let error_block = Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Red))
                    .title(" ERROR ")
                    .padding(Padding::new(1, 1, 1, 1));

                frame.render_widget(
                    Paragraph::new(error.as_str())
                        .style(Style::default().fg(Color::Red))
                        .block(error_block)
                        .wrap(Wrap { trim: false }),
                    area,
                );
            }
        }
    }
}

fn render_instructions(frame: &mut Frame, area: Rect) {
    let instructions = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("CSV Format:", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Account,Type,Date,Amount", Style::default().fg(Color::DarkGray)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Type:", Style::default().fg(Color::Yellow)),
            Span::styled(" BILLABLE or LEDGER", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("Date:", Style::default().fg(Color::Yellow)),
            Span::styled(" YYYY-MM-DD", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("Amount:", Style::default().fg(Color::Yellow)),
            Span::styled(" Positive decimal (e.g., 20.58)", Style::default().fg(Color::White)),
        ]),
    ];

    let instructions_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" HELP ")
        .padding(Padding::new(2, 2, 1, 1));

    frame.render_widget(
        Paragraph::new(instructions)
            .block(instructions_block)
            .wrap(Wrap { trim: true }),
        area,
    );
}
