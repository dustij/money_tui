use super::{ImportViewModel, viewmodel::SearchMode};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Padding, Paragraph, Wrap},
    Frame,
};

pub fn render(vm: &mut ImportViewModel, frame: &mut Frame) {
    let area = frame.area();

    // Main container with dynamic footer
    let footer = get_footer_help(vm);
    let main_block = Block::bordered()
        .title(" IMPORT FROM CSV ")
        .title_bottom(footer)
        .style(Style::default().fg(Color::White));

    frame.render_widget(main_block.clone(), area);
    let inner = main_block.inner(area);

    match vm.search_mode {
        SearchMode::Normal => render_normal_mode(vm, frame, inner),
        SearchMode::Searching => render_search_mode(vm, frame, inner),
    }
}

fn get_footer_help(vm: &ImportViewModel) -> Line<'static> {
    match vm.search_mode {
        SearchMode::Normal => Line::from(vec![
            " Back".white(),
            " <Esc> ".bold().cyan(),
            " | ".dark_gray(),
            " Search Files".white(),
            " </> ".bold().yellow(),
            " | ".dark_gray(),
            " Rescan".white(),
            " <r> ".bold().magenta(),
            " | ".dark_gray(),
            " Import".white(),
            " <Enter> ".bold().green(),
        ])
        .centered(),
        SearchMode::Searching => Line::from(vec![
            " Exit Search".white(),
            " <Esc> ".bold().cyan(),
            " | ".dark_gray(),
            " Navigate".white(),
            " <↑/k ↓/j> ".bold().yellow(),
            " | ".dark_gray(),
            " Select".white(),
            " <Enter> ".bold().green(),
        ])
        .centered(),
    }
}

fn render_normal_mode(vm: &ImportViewModel, frame: &mut Frame, area: Rect) {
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
        .split(area);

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

fn render_search_mode(vm: &mut ImportViewModel, frame: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![
            Constraint::Length(3),  // Current path display
            Constraint::Length(3),  // Search query input
            Constraint::Min(10),    // File list
            Constraint::Length(8),  // Instructions
        ])
        .split(area);

    render_current_path_display(vm, frame, chunks[0]);
    render_search_input(vm, frame, chunks[1]);
    render_file_list(vm, frame, chunks[2]);
    render_search_instructions(vm, frame, chunks[3]);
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

fn render_current_path_display(vm: &ImportViewModel, frame: &mut Frame, area: Rect) {
    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" CURRENT PATH ")
        .padding(Padding::horizontal(1));

    let path_text = if vm.file_path_input.is_empty() {
        "(no file selected)".to_string()
    } else {
        vm.file_path_input.clone()
    };

    frame.render_widget(
        Paragraph::new(path_text)
            .style(Style::default().fg(Color::DarkGray))
            .block(input_block),
        area,
    );
}

fn render_search_input(vm: &ImportViewModel, frame: &mut Frame, area: Rect) {
    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .title(" SEARCH ")
        .padding(Padding::horizontal(1));

    let search_text = format!("/ {}_", vm.search_query);

    frame.render_widget(
        Paragraph::new(search_text)
            .style(Style::default().fg(Color::Yellow))
            .block(input_block),
        area,
    );
}

fn render_file_list(vm: &mut ImportViewModel, frame: &mut Frame, area: Rect) {
    let list_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .title(" CSV FILES ")
        .padding(Padding::horizontal(1));

    if vm.filtered_files.is_empty() {
        let message = if vm.discovered_files.is_empty() {
            "No CSV files found"
        } else {
            "No matching files"
        };

        frame.render_widget(
            Paragraph::new(message)
                .style(Style::default().fg(Color::DarkGray))
                .block(list_block),
            area,
        );
    } else {
        let items: Vec<ListItem> = vm
            .filtered_files
            .iter()
            .enumerate()
            .map(|(i, file)| {
                let is_selected = vm.file_list_state.selected() == Some(i);
                let prefix = if is_selected { ">> " } else { "   " };
                let text = format!("{} 📄 {}", prefix, file.display_name);

                let style = if is_selected {
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };

                ListItem::new(text).style(style)
            })
            .collect();

        let list = List::new(items).block(list_block);

        frame.render_stateful_widget(list, area, &mut vm.file_list_state);
    }
}

fn render_search_instructions(vm: &ImportViewModel, frame: &mut Frame, area: Rect) {
    let scan_dir = vm.scan_directory.to_string_lossy();
    let found_count = vm.discovered_files.len();
    let matching_count = vm.filtered_files.len();

    let instructions = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Scanning: ", Style::default().fg(Color::Cyan)),
            Span::styled(scan_dir, Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("Found: ", Style::default().fg(Color::Cyan)),
            Span::styled(
                format!("{} CSV files | {} matching", found_count, matching_count),
                Style::default().fg(Color::White),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Type to filter files by path", Style::default().fg(Color::DarkGray)),
        ]),
    ];

    let instructions_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" INFO ")
        .padding(Padding::new(1, 1, 0, 0));

    frame.render_widget(
        Paragraph::new(instructions)
            .block(instructions_block)
            .wrap(Wrap { trim: true }),
        area,
    );
}
