use super::{NotificationsViewModel, ViewMode};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Padding, Paragraph, Wrap},
    Frame,
};

pub fn render(vm: &NotificationsViewModel, frame: &mut Frame, app_data: &crate::context::AppData) {
    let area = frame.area();

    // Main container
    let main_block = Block::bordered()
        .title(" NOTIFICATIONS ")
        .title_bottom(
            Line::from(vec![
                " Quit".white(),
                " <q> ".bold().magenta(),
                " | ".dark_gray(),
                " Back".white(),
                " <h/←/Esc> ".bold().cyan(),
                " | ".dark_gray(),
                " Add Transaction".white(),
                " <Enter/l/→> ".bold().green(),
            ])
            .centered(),
        )
        .style(Style::default().fg(Color::White));

    frame.render_widget(main_block.clone(), area);
    let inner = main_block.inner(area);

    match vm.view_mode {
        ViewMode::ViewNotifications => {
            if app_data.notifications.is_empty() {
                // No notifications
                let no_notifications_block = Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Green))
                    .title(" ALL CLEAR ")
                    .padding(Padding::new(2, 2, 1, 1));

                frame.render_widget(
                    Paragraph::new("No accounts need attention.\nAll bills are up to date!")
                        .style(Style::default().fg(Color::Green))
                        .block(no_notifications_block)
                        .centered(),
                    inner,
                );
            } else {
                // Render list of accounts with notifications
                render_notification_list(vm, app_data, frame, inner);
            }
        }
        ViewMode::AddTransaction => {
            render_add_transaction_wizard(vm, app_data, frame, inner);
        }
    }
}

fn render_notification_list(
    vm: &NotificationsViewModel,
    app_data: &crate::context::AppData,
    frame: &mut Frame,
    area: ratatui::layout::Rect,
) {
    let items: Vec<ListItem> = app_data
        .notifications
        .iter()
        .map(|notification| {
            let missing_count = notification.missing_bills.len();

            let line = Line::from(vec![
                Span::styled(
                    notification.account_name.clone(),
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(" ({} missing)", missing_count),
                    Style::default().fg(Color::Red),
                ),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .title(" ACCOUNTS NEEDING ATTENTION ")
        .padding(Padding::new(1, 1, 1, 1));

    let list = List::new(items)
        .block(list_block)
        .style(Style::default().fg(Color::White))
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    // Split area to show details on the right
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);

    frame.render_stateful_widget(list, chunks[0], &mut vm.account_list_state.clone());

    // Render details for selected account
    if let Some(selected_idx) = vm.account_list_state.selected() {
        if let Some(notification) = app_data.notifications.get(selected_idx) {
            render_notification_details(notification, frame, chunks[1]);
        }
    }
}

fn render_notification_details(
    notification: &crate::notifications::AccountNotification,
    frame: &mut Frame,
    area: ratatui::layout::Rect,
) {
    let mut lines = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Account: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                notification.account_name.clone(),
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Missing Bills:",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
    ];

    for missing_bill in &notification.missing_bills {
        let expected_date = missing_bill.expected_date;
        let ref_date = missing_bill.reference_transaction.date();
        let ref_amount = missing_bill.reference_transaction.amount().format();

        // Format the expected date nicely
        let month_name = match expected_date.month() {
            time::Month::January => "Jan",
            time::Month::February => "Feb",
            time::Month::March => "Mar",
            time::Month::April => "Apr",
            time::Month::May => "May",
            time::Month::June => "Jun",
            time::Month::July => "Jul",
            time::Month::August => "Aug",
            time::Month::September => "Sep",
            time::Month::October => "Oct",
            time::Month::November => "Nov",
            time::Month::December => "Dec",
        };

        let ref_month_name = match ref_date.month() {
            time::Month::January => "Jan",
            time::Month::February => "Feb",
            time::Month::March => "Mar",
            time::Month::April => "Apr",
            time::Month::May => "May",
            time::Month::June => "Jun",
            time::Month::July => "Jul",
            time::Month::August => "Aug",
            time::Month::September => "Sep",
            time::Month::October => "Oct",
            time::Month::November => "Nov",
            time::Month::December => "Dec",
        };

        lines.push(Line::from(vec![
            Span::styled("  • ", Style::default().fg(Color::Red)),
            Span::styled(
                format!("{} {}", month_name, expected_date.day()),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
        ]));

        lines.push(Line::from(vec![
            Span::styled("    ", Style::default()),
            Span::styled(
                format!("(had {} {}: {})", ref_month_name, ref_date.day(), ref_amount),
                Style::default().fg(Color::DarkGray),
            ),
        ]));
        lines.push(Line::from(""));
    }

    let details_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(" DETAILS ")
        .padding(Padding::new(2, 2, 1, 1));

    frame.render_widget(
        Paragraph::new(lines)
            .block(details_block)
            .style(Style::default().fg(Color::White)),
        area,
    );
}

fn render_add_transaction_wizard(vm: &NotificationsViewModel, app_data: &crate::context::AppData, frame: &mut Frame, area: Rect) {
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
        .title(" AMOUNT (dollars.cents) ")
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

    // Instructions with account name and missing bill info
    let account_name = vm.selected_account_name.as_deref().unwrap_or("Unknown");

    let mut instructions = vec![
        Line::from(""),
        Line::from(vec![
            Span::styled("Account: ", Style::default().fg(Color::Cyan)),
            Span::styled(account_name, Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
    ];

    // Add missing bill info if available
    if let Some(notification_idx) = vm.selected_notification_index {
        if let Some(notification) = app_data.notifications.get(notification_idx) {
            if let Some(first_missing) = notification.missing_bills.first() {
                let ref_date = first_missing.reference_transaction.date();
                let ref_amount = first_missing.reference_transaction.amount().format();
                let expected_date = first_missing.expected_date;

                let ref_month_name = match ref_date.month() {
                    time::Month::January => "Jan",
                    time::Month::February => "Feb",
                    time::Month::March => "Mar",
                    time::Month::April => "Apr",
                    time::Month::May => "May",
                    time::Month::June => "Jun",
                    time::Month::July => "Jul",
                    time::Month::August => "Aug",
                    time::Month::September => "Sep",
                    time::Month::October => "Oct",
                    time::Month::November => "Nov",
                    time::Month::December => "Dec",
                };

                let exp_month_name = match expected_date.month() {
                    time::Month::January => "Jan",
                    time::Month::February => "Feb",
                    time::Month::March => "Mar",
                    time::Month::April => "Apr",
                    time::Month::May => "May",
                    time::Month::June => "Jun",
                    time::Month::July => "Jul",
                    time::Month::August => "Aug",
                    time::Month::September => "Sep",
                    time::Month::October => "Oct",
                    time::Month::November => "Nov",
                    time::Month::December => "Dec",
                };

                instructions.push(Line::from(vec![
                    Span::styled("Expected: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(
                        format!("{} {}", exp_month_name, expected_date.day()),
                        Style::default().fg(Color::Yellow),
                    ),
                ]));
                instructions.push(Line::from(vec![
                    Span::styled("Last bill: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(
                        format!("{} {} - {}", ref_month_name, ref_date.day(), ref_amount),
                        Style::default().fg(Color::Blue),
                    ),
                ]));
                instructions.push(Line::from(""));
            }
        }
    }

    instructions.extend(vec![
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
    ]);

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
