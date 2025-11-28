use super::HomeViewModel;
use ratatui::{
    Frame,
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, List, Padding},
};

pub fn render(vm: &HomeViewModel, frame: &mut Frame) {
    let area = frame.area();

    let block = Block::bordered()
        .title(" HOME ")
        .padding(Padding::new(2, 2, 1, 1))
        .title_bottom(Line::from(vec![" Quit".white(), " <q> ".bold().magenta()]).centered())
        .style(Style::default().fg(Color::White));

    let items: Vec<_> = vm.items.iter().map(|s| s.as_str()).collect();

    let list = List::new(items)
        .block(block)
        .style(Style::default().fg(Color::White))
        .highlight_style(Style::default().fg(Color::Yellow))
        .highlight_symbol(">> ");

    frame.render_stateful_widget(list, area, &mut vm.state.clone());
}
