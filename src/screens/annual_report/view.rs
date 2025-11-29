use super::{AnnualReportViewModel, Mode, VisualPanel};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, List, ListItem, Padding, Paragraph, Row, Table},
    Frame,
};

const MONTH_LABELS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub fn render(vm: &mut AnnualReportViewModel, frame: &mut Frame) {
    let area = frame.area();

    match vm.mode {
        Mode::Normal => render_normal_mode(vm, frame, area),
        Mode::Visual => render_visual_mode(vm, frame, area),
        Mode::YearInput => render_year_input_mode(vm, frame, area),
    }
}

fn render_normal_mode(vm: &mut AnnualReportViewModel, frame: &mut Frame, area: Rect) {
    // Main container
    let footer = Line::from(vec![
        " Back".white(),
        " <Esc/←/h> ".bold().cyan(),
        " | ".dark_gray(),
        " Visual Mode".white(),
        " <v> ".bold().green(),
        " | ".dark_gray(),
        " Change Year".white(),
        " </> ".bold().magenta(),
        " | ".dark_gray(),
        " Navigate".white(),
        " <↑/k ↓/j> ".bold().yellow(),
    ])
    .centered();

    let main_block = Block::bordered()
        .title(format!(" ANNUAL REPORT - {} ", vm.year))
        .title_bottom(footer)
        .style(Style::default().fg(Color::White))
        .border_style(Style::default().fg(Color::Yellow))
        .padding(Padding::new(1, 1, 0, 0));

    frame.render_widget(main_block.clone(), area);
    let inner = main_block.inner(area);

    render_table(vm, frame, inner, false); // false = normal mode (no highlighting)
}

fn render_visual_mode(vm: &mut AnnualReportViewModel, frame: &mut Frame, area: Rect) {
    // Split screen horizontally - table takes 3/4, transaction list takes 1/4
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(75), Constraint::Percentage(25)])
        .split(area);

    // Determine which panel is focused
    let table_focused = vm.visual_panel == VisualPanel::Table;
    let table_border_color = if table_focused {
        Color::Yellow
    } else {
        Color::DarkGray
    };

    // Render table on left
    let table_block = Block::bordered()
        .title(format!(" ANNUAL REPORT - {} ", vm.year))
        .border_style(Style::default().fg(table_border_color))
        .padding(Padding::new(1, 1, 0, 0));

    frame.render_widget(table_block.clone(), chunks[0]);
    let table_inner = table_block.inner(chunks[0]);
    render_table(vm, frame, table_inner, true); // true = visual mode

    // Render transaction list on right
    render_transaction_list(vm, frame, chunks[1]);
}

fn render_year_input_mode(vm: &mut AnnualReportViewModel, frame: &mut Frame, area: Rect) {
    let footer = Line::from(vec![
        " Cancel".white(),
        " <Esc> ".bold().cyan(),
        " | ".dark_gray(),
        " Submit".white(),
        " <Enter> ".bold().green(),
    ])
    .centered();

    let main_block = Block::bordered()
        .title(format!(" ANNUAL REPORT - {} ", vm.year))
        .title_bottom(footer)
        .style(Style::default().fg(Color::White))
        .border_style(Style::default().fg(Color::Yellow))
        .padding(Padding::new(1, 1, 0, 0));

    frame.render_widget(main_block.clone(), area);
    let inner = main_block.inner(area);

    // Split into year input at top and table below
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Year input
            Constraint::Min(0),    // Table
        ])
        .split(inner);

    // Render year input box
    render_year_input_box(vm, frame, chunks[0]);

    // Render table below
    render_table(vm, frame, chunks[1], false);
}

fn render_year_input_box(vm: &AnnualReportViewModel, frame: &mut Frame, area: Rect) {
    let input_text = format!("> {}_", vm.year_input);

    let (border_color, title) = if let Some(error) = &vm.year_input_error {
        (Color::Red, format!(" YEAR (Error: {}) ", error))
    } else {
        (Color::Cyan, " YEAR ".to_string())
    };

    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color))
        .title(title)
        .padding(Padding::new(1, 1, 0, 0));

    frame.render_widget(
        Paragraph::new(input_text)
            .style(Style::default().fg(Color::Cyan))
            .block(input_block),
        area,
    );
}

fn render_table(vm: &mut AnnualReportViewModel, frame: &mut Frame, area: Rect, visual_mode: bool) {
    if vm.account_rows.is_empty() {
        let empty_msg = Paragraph::new("No accounts to display")
            .style(Style::default().fg(Color::DarkGray))
            .centered();
        frame.render_widget(empty_msg, area);
        return;
    }

    // Create header
    let mut header_cells = vec![Cell::from(Span::styled(
        "Account",
        Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
    ))];

    for month_label in MONTH_LABELS.iter() {
        let style = Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD);
        header_cells.push(Cell::from(Span::styled(*month_label, style)));
    }

    let header = Row::new(header_cells).height(1);

    // Create data rows
    let mut rows = Vec::new();
    for account_row in &vm.account_rows {
        let mut cells = Vec::new();

        // Account name (truncate if too long)
        let account_name = if account_row.account_name.len() > 18 {
            format!("{}…", &account_row.account_name[..17])
        } else {
            account_row.account_name.clone()
        };
        cells.push(Cell::from(account_name));

        // Monthly totals
        for maybe_money in account_row.monthly_totals.iter() {
            let cell_content = if let Some(money) = maybe_money {
                money.format()
            } else {
                "-".to_string()
            };

            cells.push(Cell::from(cell_content).style(Style::default().fg(Color::White)));
        }

        rows.push(Row::new(cells));
    }

    // Add total row
    let mut total_cells = vec![Cell::from(Span::styled(
        "TOTAL",
        Style::default()
            .fg(Color::Magenta)
            .add_modifier(Modifier::BOLD),
    ))];

    for maybe_money in vm.total_row.iter() {
        let cell_content = if let Some(money) = maybe_money {
            money.format()
        } else {
            "-".to_string()
        };

        let style = Style::default()
            .fg(Color::Magenta)
            .add_modifier(Modifier::BOLD);

        total_cells.push(Cell::from(cell_content).style(style));
    }

    rows.push(Row::new(total_cells));

    // Create column widths
    let mut widths = vec![Constraint::Length(20)]; // Account name
    widths.extend(vec![Constraint::Length(12); 12]); // 12 months

    let table = if visual_mode {
        // In visual mode, show highlighting
        Table::new(rows, widths)
            .header(header)
            .row_highlight_style(
                Style::default()
                    .add_modifier(Modifier::REVERSED)
                    .fg(Color::Yellow),
            )
            .highlight_symbol(">> ")
    } else {
        // In normal mode, no highlighting
        Table::new(rows, widths).header(header)
    };

    frame.render_stateful_widget(table, area, &mut vm.table_state.clone());
}

fn render_transaction_list(vm: &mut AnnualReportViewModel, frame: &mut Frame, area: Rect) {
    let selected_account_name = vm
        .get_selected_account()
        .map(|a| a.name().to_string())
        .unwrap_or_else(|| "Unknown".to_string());

    let footer = Line::from(vec![
        " Exit Visual".white(),
        " <v/Esc> ".bold().cyan(),
        " | ".dark_gray(),
        " Switch Panel".white(),
        " <←/h →/l> ".bold().magenta(),
        " | ".dark_gray(),
        " Navigate".white(),
        " <↑/k ↓/j> ".bold().yellow(),
    ])
    .centered();

    let transaction_focused = vm.visual_panel == VisualPanel::TransactionList;
    let list_border_color = if transaction_focused {
        Color::Yellow
    } else {
        Color::DarkGray
    };

    let list_block = Block::bordered()
        .title(format!(" {} - {} ", selected_account_name, vm.year))
        .title_bottom(footer)
        .border_style(Style::default().fg(list_border_color))
        .padding(Padding::new(1, 1, 1, 1));

    let transactions = vm.get_selected_account_transactions();

    if transactions.is_empty() {
        let empty_msg = Paragraph::new(format!("No transactions in {}", vm.year))
            .style(Style::default().fg(Color::DarkGray))
            .block(list_block)
            .centered();
        frame.render_widget(empty_msg, area);
        return;
    }

    let items: Vec<ListItem> = transactions
        .iter()
        .map(|txn| {
            let date_str = format!("{}", txn.date());
            let amount_str = txn.amount().format();

            Line::from(vec![
                Span::styled(date_str, Style::default().fg(Color::Cyan)),
                Span::raw("  "),
                Span::styled(amount_str, Style::default().fg(Color::Green)),
            ])
        })
        .map(ListItem::new)
        .collect();

    let list = List::new(items)
        .block(list_block)
        .highlight_style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    frame.render_stateful_widget(list, area, &mut vm.transaction_list_state.clone());
}
