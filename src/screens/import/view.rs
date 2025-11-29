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
        .style(Style::default().fg(Color::White))
        .border_style(Style::default().fg(Color::Yellow))
        .padding(Padding::new(1, 1, 0, 0));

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
    // Always use consistent 3-section layout
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // File path input
            Constraint::Length(3), // Status/Result
            Constraint::Min(0),    // Instructions
        ])
        .split(area);

    // File path input
    render_file_path_input(vm, frame, chunks[0]);

    // Status/Result display
    render_status(vm, frame, chunks[1]);

    // Instructions
    render_instructions(frame, chunks[2]);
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
        .border_style(Style::default().fg(Color::Cyan))
        .title(" FILE PATH ")
        .padding(Padding::horizontal(1));

    let input_text = format!("> {}_", vm.file_path_input);

    frame.render_widget(
        Paragraph::new(input_text)
            .style(Style::default().fg(Color::Cyan))
            .block(input_block),
        area,
    );
}

fn render_status(vm: &ImportViewModel, frame: &mut Frame, area: Rect) {
    let (text, color) = if let Some(result) = &vm.import_result {
        match result {
            Ok(messages) => {
                // Show the first message (summary) in the status bar
                let summary = messages.first()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "Import completed".to_string());
                (summary, Color::Green)
            }
            Err(error) => (error.clone(), Color::Red)
        }
    } else {
        ("Ready to import".to_string(), Color::White)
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

fn render_instructions(frame: &mut Frame, area: Rect) {
    let instructions = vec![
        Line::from(vec![
            Span::styled("Instructions:", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("1. Enter the "),
            Span::styled("file path", Style::default().fg(Color::Cyan)),
            Span::raw(" or press "),
            Span::styled("/", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::raw(" to search for CSV files"),
        ]),
        Line::from(vec![
            Span::raw("2. Press "),
            Span::styled("Enter", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw(" to import transactions"),
        ]),
        Line::from(vec![
            Span::raw("3. CSV format: "),
            Span::styled("Account,Type,Date,Amount", Style::default().fg(Color::Cyan)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("CSV Details:", Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::raw("  • Type: "),
            Span::styled("BILLABLE", Style::default().fg(Color::Cyan)),
            Span::raw(" or "),
            Span::styled("LEDGER", Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::raw("  • Date: "),
            Span::styled("YYYY-MM-DD", Style::default().fg(Color::Cyan)),
            Span::raw(" (e.g., 2024-01-15)"),
        ]),
        Line::from(vec![
            Span::raw("  • Amount: Positive decimal (e.g., 20.58)"),
        ]),
    ];

    let instructions_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" HELP ")
        .padding(Padding::new(1, 1, 1, 1));

    frame.render_widget(
        Paragraph::new(instructions)
            .block(instructions_block),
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
        .border_style(Style::default().fg(Color::Cyan))
        .title(" SEARCH ")
        .padding(Padding::horizontal(1));

    let search_text = format!("/ {}_", vm.search_query);

    frame.render_widget(
        Paragraph::new(search_text)
            .style(Style::default().fg(Color::Cyan))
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
