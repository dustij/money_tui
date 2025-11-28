use super::NotificationsViewModel;
use ratatui::{
    Frame,
    style::{Stylize, Style, Color},
    text::Line,
    widgets::{Block, List, Padding},
};

pub fn render(vm: &NotificationsViewModel, frame: &mut Frame) {
    let area = frame.area();

    let block = Block::bordered()
        .title(" NOTIFICATIONS ")
        .padding(Padding::new(2, 2, 1, 1))
        .title_bottom(
            Line::from(vec![" Quit".white(), " <q> ".bold().magenta()])
                .centered()
        )
        .style(Style::default().fg(Color::White));

    let items: Vec<_> = vm.items.iter().map(|s| s.as_str()).collect();

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().fg(Color::Yellow))
        .highlight_symbol(">>");

    frame.render_stateful_widget(list, area, &mut vm.state.clone());
}
