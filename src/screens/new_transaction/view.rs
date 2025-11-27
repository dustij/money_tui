use super::{InputMode, NewTransactionViewModel};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, List, Padding, Paragraph},
};

pub fn render(vm: &NewTransactionViewModel, frame: &mut Frame) {
    let outer = Block::bordered()
        .title(" ADD NEW TRANSACTION ")
        .style(Style::default().fg(Color::Green));
    let area = frame.area();
    let outer = outer.padding(Padding::new(2, 2, 1, 1));
    frame.render_widget(outer.clone(), area);
    let inner = outer.inner(area);

    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(3),
    ])
    .split(inner);
    let input_area = chunks[0];
    let list_area = chunks[1];

    let (input_title, input_color) = match vm.mode {
        InputMode::Normal => (" ACCOUNT (ENTER to set, / to search) ", Color::Green),
        InputMode::Search => (" SEARCH (type to filter, Esc to exit) ", Color::Yellow),
    };
    let input_block = Block::bordered()
        .title(input_title)
        .padding(Padding::horizontal(1))
        .style(Style::default().fg(input_color));
    let input_line = format!("> {}", vm.input);
    frame.render_widget(
        Paragraph::new(input_line).style(Style::default().fg(Color::White)).block(input_block),
        input_area,
    );

    let mut list_items: Vec<_> = vm.filtered.iter().map(|s| s.as_str()).collect();
    if list_items.is_empty() {
        list_items.push("<no matches>");
    }

    let list = List::new(list_items)
        .block(
            Block::bordered()
                .title(" ACCOUNTS (j/k or arrows, ENTER to choose) ")
                .padding(Padding::new(2, 2, 1, 1))
                .title_bottom(
                    Line::from(vec![" Quit".white(), " <q> ".bold().magenta()])
                        .centered(),
                )
                .style(Style::default().fg(Color::Green)),
        )
        .style(Style::default().fg(Color::White))
        .highlight_style(Style::default().fg(Color::Yellow))
        .highlight_symbol(">> ");

    frame.render_stateful_widget(list, list_area, &mut vm.state.clone());
}
