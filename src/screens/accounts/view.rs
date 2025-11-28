use super::{AccountsViewModel, DetailMode, Panel, SearchMode};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Padding, Paragraph, Wrap},
    Frame,
};

pub fn render(vm: &mut AccountsViewModel, frame: &mut Frame) {
    let area = frame.area();

    // Main container
    let main_block = Block::bordered()
        .title(" ACCOUNTS ")
        .title_bottom(
            Line::from(vec![
                " Quit".white(),
                " <q> ".bold().magenta(),
                " | ".dark_gray(),
                " New Transaction".white(),
                " <n> ".bold().cyan(),
                " | ".dark_gray(),
                " Add Account".white(),
                " <a> ".bold().green(),
                " | ".dark_gray(),
                " Delete".white(),
                " <d> ".bold().red(),
            ])
            .centered(),
        )
        .style(Style::default().fg(Color::White));

    frame.render_widget(main_block.clone(), area);
    let inner = main_block.inner(area);

    // Split into two panels: left (accounts) and right (details)
    let panels = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(inner);

    render_account_list(vm, frame, panels[0]);
    render_account_detail(vm, frame, panels[1]);
}

fn render_account_list(vm: &AccountsViewModel, frame: &mut Frame, area: Rect) {
    let is_focused = vm.active_panel == Panel::AccountList;
    let border_color = if is_focused {
        Color::Yellow
    } else {
        Color::DarkGray
    };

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

    let title = if is_focused {
        if vm.search_mode == SearchMode::Searching {
            " ACCOUNTS [Esc=Exit Search, ↑/k ↓/j=Nav, Enter=Select] "
        } else {
            " ACCOUNTS [←/h=Home, ↑/k ↓/j=Nav, →/l=Details, /=Search] "
        }
    } else {
        " ACCOUNTS "
    };

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color))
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

fn render_account_detail(vm: &AccountsViewModel, frame: &mut Frame, area: Rect) {
    let is_focused = vm.active_panel == Panel::AccountDetail;
    let border_color = if is_focused {
        Color::Yellow
    } else {
        Color::DarkGray
    };

    match vm.detail_mode {
        DetailMode::ViewTransactions => {
            render_transaction_list(vm, frame, area, border_color, is_focused);
        }
        DetailMode::AddTransaction => {
            render_add_transaction_wizard(vm, frame, area, border_color);
        }
        DetailMode::AddAccount => {
            render_add_account_wizard(vm, frame, area, border_color);
        }
    }
}

fn render_transaction_list(
    vm: &AccountsViewModel,
    frame: &mut Frame,
    area: Rect,
    border_color: Color,
    is_focused: bool,
) {
    if let Some(account) = vm.selected_account() {
        let transactions: Vec<_> = account.transactions().iter().collect();

        let items: Vec<ListItem> = transactions
            .iter()
            .map(|txn| {
                let date_str = txn.date().to_string();
                let amount_str = txn.amount().format();
                let amount_color = if txn.amount().cents() >= 0 {
                    Color::Green
                } else {
                    Color::Red
                };

                let line = Line::from(vec![
                    Span::styled(date_str, Style::default().fg(Color::Cyan)),
                    Span::raw("  "),
                    Span::styled(amount_str, Style::default().fg(amount_color)),
                ]);
                ListItem::new(line)
            })
            .collect();

        let title = if is_focused {
            " TRANSACTIONS [←/h=Back, ↑/k ↓/j=Nav, n=New, d=Delete] "
        } else {
            " TRANSACTIONS "
        };

        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(border_color))
                .title(title)
                .padding(Padding::new(1, 1, 1, 1)),
        );

        // Only show highlight when focused
        let list = if is_focused {
            list.highlight_style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol(">> ")
        } else {
            list
        };

        frame.render_stateful_widget(list, area, &mut vm.transaction_list_state.clone());
    } else {
        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color))
            .title(" NO ACCOUNT SELECTED ")
            .padding(Padding::new(1, 1, 1, 1));

        frame.render_widget(
            Paragraph::new("Select an account from the left panel")
                .block(block)
                .wrap(Wrap { trim: true }),
            area,
        );
    }
}

fn render_add_transaction_wizard(
    vm: &AccountsViewModel,
    frame: &mut Frame,
    area: Rect,
    border_color: Color,
) {
    let has_error = vm.wizard_error.is_some();

    let constraints = if has_error {
        vec![
            Constraint::Length(5), // Step 0: Date
            Constraint::Length(5), // Step 1: Amount
            Constraint::Length(3), // Error message
            Constraint::Min(3),    // Instructions
        ]
    } else {
        vec![
            Constraint::Length(5), // Step 0: Date
            Constraint::Length(5), // Step 1: Amount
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
        .border_style(Style::default().fg(if vm.wizard_step == 0 {
            Color::Yellow
        } else {
            Color::DarkGray
        }))
        .title(" DATE (YYYY-MM-DD) ")
        .padding(Padding::horizontal(1));

    let date_text = if vm.wizard_step == 0 {
        format!("> {}_", vm.wizard_date_input)
    } else {
        format!("> {}", vm.wizard_date_input)
    };

    frame.render_widget(Paragraph::new(date_text).block(date_block), chunks[0]);

    // Amount input
    let amount_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if vm.wizard_step == 1 {
            Color::Yellow
        } else {
            Color::DarkGray
        }))
        .title(" AMOUNT (dollars.cents, negative for expenses) ")
        .padding(Padding::horizontal(1));

    let amount_text = if vm.wizard_step == 1 {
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
    let account_name = vm.selected_account()
        .map(|acc| acc.name())
        .unwrap_or("Unknown");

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
                format!("{}/2", vm.wizard_step + 1),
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
        .border_style(Style::default().fg(border_color))
        .title(" HELP ")
        .padding(Padding::new(2, 2, 1, 1));

    frame.render_widget(
        Paragraph::new(instructions)
            .block(instructions_block)
            .wrap(Wrap { trim: true }),
        instructions_chunk,
    );
}

fn render_add_account_wizard(
    vm: &AccountsViewModel,
    frame: &mut Frame,
    area: Rect,
    border_color: Color,
) {
    use crate::models::AccountKind;

    let has_error = vm.account_error.is_some();

    let constraints = if has_error {
        vec![
            Constraint::Length(5), // Name input
            Constraint::Length(5), // Kind selection
            Constraint::Length(3), // Error message
            Constraint::Min(3),    // Instructions
        ]
    } else {
        vec![
            Constraint::Length(5), // Name input
            Constraint::Length(5), // Kind selection
            Constraint::Min(3),    // Instructions
        ]
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(area);

    // Name input
    let name_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if vm.account_wizard_step == 0 {
            Color::Yellow
        } else {
            Color::DarkGray
        }))
        .title(" ACCOUNT NAME ")
        .padding(Padding::horizontal(1));

    let name_text = if vm.account_wizard_step == 0 {
        format!("> {}_", vm.account_name_input)
    } else {
        format!("> {}", vm.account_name_input)
    };

    frame.render_widget(Paragraph::new(name_text).block(name_block), chunks[0]);

    // Kind selection
    let kind_options = [
        (AccountKind::Billable, "[B] Billable"),
        (AccountKind::Ledger, "[L] Ledger"),
    ];

    let selected_kind = if vm.account_kind_index == 0 {
        AccountKind::Billable
    } else {
        AccountKind::Ledger
    };

    let kind_text = kind_options
        .iter()
        .map(|(kind, label)| {
            if *kind == selected_kind {
                format!("  ▶ {}", label)
            } else {
                format!("    {}", label)
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    let kind_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if vm.account_wizard_step == 1 {
            Color::Yellow
        } else {
            Color::DarkGray
        }))
        .title(" TYPE ")
        .padding(Padding::horizontal(1));

    frame.render_widget(Paragraph::new(kind_text).block(kind_block), chunks[1]);

    // Error message (if any)
    let instructions_chunk = if has_error {
        if let Some(error) = &vm.account_error {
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

    // Instructions
    let instructions = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Step: ", Style::default().fg(Color::Cyan)),
            Span::styled(
                format!("{}/2", vm.account_wizard_step + 1),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("Tab", Style::default().fg(Color::Green)),
            Span::raw(": Next field  "),
            Span::styled("Shift+Tab", Style::default().fg(Color::Green)),
            Span::raw(": Previous"),
        ]),
        Line::from(vec![
            Span::styled("↑/k ↓/j", Style::default().fg(Color::Green)),
            Span::raw(": Select type (when focused)"),
        ]),
        Line::from(vec![
            Span::styled("Enter", Style::default().fg(Color::Green)),
            Span::raw(": Next/Create  "),
            Span::styled("Esc", Style::default().fg(Color::Red)),
            Span::raw(": Cancel"),
        ]),
    ];

    let instructions_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .title(" HELP ")
        .padding(Padding::new(2, 2, 1, 1));

    frame.render_widget(
        Paragraph::new(instructions)
            .block(instructions_block)
            .wrap(Wrap { trim: true }),
        instructions_chunk,
    );
}
