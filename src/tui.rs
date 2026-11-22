use std::{cmp::Ordering, io::Stdout};

use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Style, Stylize},
    widgets::{Block, Paragraph},
};

use crate::card::{Card, CardAsString};
use crate::game::{Game, PLAYING_DECK_SIZE, State, Winner};

const PROFIT_SCALE: f32 = 2000.0;

pub struct TUI<'a> {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    border: Block<'a>,
}

impl<'a> TUI<'a> {
    pub fn new() -> Self {
        let terminal = ratatui::init();

        let border = Block::bordered()
            .title_top("blackjack")
            .title_bottom("q: quit, h: hit, s: stay, p: play, i/d: ↑/↓ bet")
            .title_alignment(Alignment::Center);

        Self { terminal, border }
    }

    pub fn draw(&mut self, game: &Game) -> std::io::Result<()> {
        self.terminal.draw(|frame| {
            let area = frame.area();

            let [layout_left, layout_right] =
                Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .areas(self.border.inner(area));

            let mut border_left = Block::bordered()
                .title_top("my hand")
                .title_alignment(Alignment::Center);

            let mut border_right = Block::bordered()
                .title_top("dealer hand")
                .title_alignment(Alignment::Center);

            let [layout_my_hand, layout_chips] =
                Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .areas(border_left.inner(layout_left));

            let [layout_dealer_hand, layout_deck] =
                Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
                    .areas(border_right.inner(layout_right));

            let mut my_hand = Self::create_my_hand_widget(&game);

            let chips = Self::create_chips_widget(game.profit(), layout_chips);

            let mut dealer_hand = Self::create_dealer_hand_widget(&game);

            let deck = Self::create_deck_widget(game.deck_length(), layout_deck);

            match game.state() {
                State::Result(Winner::None) => {
                    border_left = border_left.border_style(Style::default().light_blue());
                    border_right = border_right.border_style(Style::default().light_blue());
                    my_hand = my_hand.light_blue();
                    dealer_hand = dealer_hand.light_blue();
                }
                State::Result(Winner::Me) => {
                    border_left = border_left.border_style(Style::default().light_green());
                    border_right = border_right.border_style(Style::default().light_red());
                    my_hand = my_hand.light_green();
                    dealer_hand = dealer_hand.light_red();
                }
                State::Result(Winner::Dealer) => {
                    border_left = border_left.border_style(Style::default().light_red());
                    border_right = border_right.border_style(Style::default().light_green());
                    my_hand = my_hand.light_red();
                    dealer_hand = dealer_hand.light_green();
                }
                _ => (),
            }

            frame.render_widget(&self.border, area);
            frame.render_widget(border_left, layout_left);
            frame.render_widget(border_right, layout_right);

            frame.render_widget(chips, layout_chips);
            frame.render_widget(my_hand, layout_my_hand);
            frame.render_widget(dealer_hand, layout_dealer_hand);
            frame.render_widget(deck, layout_deck);
        })?;

        Ok(())
    }

    fn create_chips_widget(profit: f32, layout_area: Rect) -> Paragraph<'a> {
        let mut text = "\n\n".to_string();

        let bar_height = layout_area.height - 4;
        let bar = "█".repeat((layout_area.width - 4) as usize);
        let cutoff = (bar_height as f32 - (bar_height as f32 * profit.abs() / PROFIT_SCALE)) as u16;

        for height in 0..bar_height {
            if height >= cutoff {
                text += &bar;
            }

            text += "\n";
        }

        text += &format!("\nprofit: {}", profit);

        let paragraph = Paragraph::new(text).alignment(Alignment::Center);

        match profit.total_cmp(&0.0) {
            Ordering::Equal => paragraph,
            Ordering::Greater => paragraph.light_green(),
            Ordering::Less => paragraph.light_red(),
        }
    }

    fn create_dealer_hand_widget(game: &Game) -> Paragraph<'a> {
        let text = format!("\n\n{}", Self::hand_to_string(game.dealer_hand()));

        Paragraph::new(text).alignment(Alignment::Center)
    }

    fn create_deck_widget(cards_remaining: usize, layout_area: Rect) -> Paragraph<'a> {
        let mut text = "\n\n".to_string();

        let bar_height = layout_area.height - 4;
        let bar = "█".repeat((layout_area.width - 4) as usize);
        let cutoff = (bar_height as f32
            - (bar_height as f32 * cards_remaining as f32 / PLAYING_DECK_SIZE as f32))
            as u16;

        for height in 0..bar_height {
            if height >= cutoff {
                text += &bar;
            }

            text += "\n";
        }

        text += &format!("\ncards: {}", cards_remaining);

        Paragraph::new(text).alignment(Alignment::Center)
    }

    fn create_my_hand_widget(game: &Game) -> Paragraph<'a> {
        let text = format!(
            "\n\n{}\nbet: {:<3}",
            Self::hand_to_string(game.my_hand()),
            game.bet()
        );

        Paragraph::new(text).alignment(Alignment::Center)
    }

    fn hand_to_string(hand: &Vec<Card>) -> String {
        if hand.is_empty() {
            return "\n\n\n\n\n\n\n".to_string();
        }

        let mut text = "".to_string();

        let mut cards_string_array: Vec<CardAsString> = Vec::new();

        for card in hand {
            cards_string_array.push(card.to_string_array());
        }

        for i in 0..cards_string_array[0].len() {
            for j in 0..cards_string_array.len() {
                text += &cards_string_array[j][i];
            }

            text += "\n";
        }

        text
    }
}
