use super::{SearchMode, NewTransactionViewModel};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Padding, Paragraph, Wrap},
    Frame,
};

pub fn render(vm: &mut NewTransactionViewModel, frame: &mut Frame) {
    let area = frame.area();

    // Main container
    let main_block = Block::bordered()
        .title(" ADD NEW TRANSACTION ")
        .title_bottom(
            Line::from(vec![
                " Quit".white(),
                " <q> ".bold().magenta(),
                " | ".dark_gray(),
                " Cancel".white(),
                " <Esc> ".bold().red(),
            ])
            .centered(),
        )
        .style(Style::default().fg(Color::White));

    frame.render_widget(main_block.clone(), area);
    let inner = main_block.inner(area);

    match vm.wizard_step {
        0 => render_account_selection(vm, frame, inner),
        1 | 2 => render_transaction_wizard(vm, frame, inner),
        _ => {}
    }
}

fn render_account_selection(vm: &NewTransactionViewModel, frame: &mut Frame, area: Rect) {
    // Split area if we're in search mode or have a filter active
    let show_search_box = vm.search_mode == SearchMode::Searching || !vm.search_query.is_empty();
    let (list_area, search_area) = if show_search_box {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(0)])
            .split(area);
        (chunks[1], Some(chunks[0]))
    } else {
        (area, None)
    };

    // Render search box
    if let Some(search_area) = search_area {
        let search_text = if vm.search_mode == SearchMode::Searching {
            format!("/ {}_", vm.search_query)
        } else {
            format!("/ {}", vm.search_query)
        };

        let (border_color, title) = if vm.search_mode == SearchMode::Searching {
            (Color::Cyan, " SEARCH ")
        } else {
            (Color::DarkGray, " FILTERED ")
        };

        let search_block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color))
            .title(title)
            .padding(Padding::horizontal(1));

        frame.render_widget(
            Paragraph::new(search_text)
                .style(Style::default().fg(Color::Yellow))
                .block(search_block),
            search_area,
        );
    }

    let items: Vec<ListItem> = vm
        .get_display_accounts()
        .iter()
        .map(|account| {
            let kind_badge = match account.kind() {
                crate::models::AccountKind::Billable => "[B]",
                crate::models::AccountKind::Ledger => "[L]",
            };
            let balance = account.total_balance();
            let line = Line::from(vec![
                Span::styled(kind_badge, Style::default().fg(Color::Cyan)),
                Span::raw(" "),
                Span::raw(account.name()),
                Span::raw(" "),
                Span::styled(balance.format(), Style::default().fg(Color::Green)),
            ]);
            ListItem::new(line)
        })
        .collect();

    let title = if vm.search_mode == SearchMode::Searching {
        " SELECT ACCOUNT [Esc=Exit Search, ↑/k ↓/j=Nav, Enter=Select] "
    } else {
        " SELECT ACCOUNT [←/h=Home, ↑/k ↓/j=Nav, →/l/Enter=Select, /=Search] "
    };

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow))
                .title(title)
                .padding(Padding::new(1, 1, 1, 1)),
        )
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    frame.render_stateful_widget(list, list_area, &mut vm.account_list_state.clone());
}

fn render_transaction_wizard(vm: &NewTransactionViewModel, frame: &mut Frame, area: Rect) {
    let has_error = vm.wizard_error.is_some();

    let constraints = if has_error {
        vec![
            Constraint::Length(5), // Step 1: Date
            Constraint::Length(5), // Step 2: Amount
            Constraint::Length(3), // Error message
            Constraint::Min(3),    // Instructions
        ]
    } else {
        vec![
            Constraint::Length(5), // Step 1: Date
            Constraint::Length(5), // Step 2: Amount
            Constraint::Min(3),    // Instructions
        ]
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    // Date input
    let date_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if vm.wizard_step == 1 {
            Color::Yellow
        } else {
            Color::DarkGray
        }))
        .title(" DATE (YYYY-MM-DD) ")
        .padding(Padding::horizontal(1));

    let date_text = if vm.wizard_step == 1 {
        format!("> {}_", vm.wizard_date_input)
    } else {
        format!("> {}", vm.wizard_date_input)
    };

    frame.render_widget(Paragraph::new(date_text).block(date_block), chunks[0]);

    // Amount input
    let amount_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if vm.wizard_step == 2 {
            Color::Yellow
        } else {
            Color::DarkGray
        }))
        .title(" AMOUNT (dollars.cents) ")
        .padding(Padding::horizontal(1));

    let amount_text = if vm.wizard_step == 2 {
        format!("> {}_", vm.wizard_amount_input)
    } else {
        format!("> {}", vm.wizard_amount_input)
    };

    frame.render_widget(Paragraph::new(amount_text).block(amount_block), chunks[1]);

    // Error message (if any)
    let instructions_chunk = if has_error {
        if let Some(error) = &vm.wizard_error {
            let error_block = Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Red))
                .title(" ERROR ")
                .padding(Padding::horizontal(1));

            frame.render_widget(
                Paragraph::new(error.as_str())
                    .style(Style::default().fg(Color::Red))
                    .block(error_block),
                chunks[2],
            );
        }
        chunks[3]
    } else {
        chunks[2]
    };

    // Instructions with account name
    let account_name = vm.selected_account_name.as_deref().unwrap_or("Unknown");

    let instructions = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Account: ", Style::default().fg(Color::Cyan)),
            Span::styled(account_name, Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Step: ", Style::default().fg(Color::Cyan)),
            Span::styled(
                format!("{}/3", vm.wizard_step),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Tab", Style::default().fg(Color::Green)),
            Span::raw(": Next field  "),
            Span::styled("Shift+Tab", Style::default().fg(Color::Green)),
            Span::raw(": Previous field"),
        ]),
        Line::from(vec![
            Span::styled("Enter", Style::default().fg(Color::Green)),
            Span::raw(": Next/Submit  "),
            Span::styled("Esc", Style::default().fg(Color::Red)),
            Span::raw(": Cancel"),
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
        instructions_chunk,
    );
}
