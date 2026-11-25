use std::{cmp::Ordering, fmt::Write, io::Stdout};

use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Style, Stylize},
    widgets::{Block, Paragraph},
};

use crate::card::{Card, CardArt};
use crate::game::{Game, PLAYING_DECK_SIZE, State, Winner};

const RNG_CHIPS: u64 = 0x6ABE_09C1_3001_720E;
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
        let width = usize::from(layout_area.width - 6);
        let height = usize::from(layout_area.height - 4);
        let area = width * height;

        if area == 0 {
            return Paragraph::default();
        }

        let filled = ((area as f32 * profit.abs() / PROFIT_SCALE) as usize).min(area);

        let mut grid = vec![height; width];
        let mut rng = RNG_CHIPS;

        for _ in 0..filled {
            let available: Vec<usize> = (0..width).filter(|&column| grid[column] > 0).collect();

            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;

            let choice = (rng as usize) % available.len();
            let column = available[choice];
            grid[column] -= 1;
        }

        let mut text = "\n\n".to_string();

        for row in 0..height {
            for column in 0..width {
                if row < grid[column] {
                    text.push(' ');
                } else {
                    text.push('');
                }
            }

            text.push('\n');
        }

        let _ = write!(text, "\nprofit: {:<5}", profit);

        let paragraph = Paragraph::new(text).alignment(Alignment::Center);

        match profit.total_cmp(&0.0) {
            Ordering::Equal => paragraph,
            Ordering::Greater => paragraph.light_green(),
            Ordering::Less => paragraph.light_red(),
        }
    }

    fn create_dealer_hand_widget(game: &Game) -> Paragraph<'a> {
        let text = format!("\n\n{}", Self::hand_to_card_art(game.dealer_hand()));

        Paragraph::new(text).alignment(Alignment::Center)
    }

    fn create_deck_widget(cards_remaining: usize, layout_area: Rect) -> Paragraph<'a> {
        let stack_size = usize::from(layout_area.width - 14);
        let rows = usize::from((layout_area.height - 4) / 7);
        let capacity = stack_size * rows;

        if capacity == 0 {
            return Paragraph::default();
        }

        let visible_cards =
            (capacity as f32 * cards_remaining as f32 / PLAYING_DECK_SIZE as f32) as usize;

        let full_rows = visible_cards / stack_size;
        let partial_row_size = visible_cards - (full_rows * stack_size);
        let empty_rows = rows - full_rows - if partial_row_size != 0 { 1 } else { 0 };

        let mut text = "\n".repeat(layout_area.height as usize - 2 - ((rows - empty_rows) * 7));

        if partial_row_size != 0 {
            let partial_row_covered = partial_row_size - 1;
            let empty_space = stack_size - partial_row_size;

            for (edge, middle) in [
                ("┌───────┐", "┐"),
                ("│       │", "│"),
                ("│       │", "│"),
                ("│   ?   │", "│"),
                ("│       │", "│"),
                ("│       │", "│"),
                ("└───────┘", "┘"),
            ] {
                text.push_str(edge);
                text.push_str(&middle.repeat(partial_row_covered));
                text.push_str(&" ".repeat(empty_space));
                text.push('\n');
            }
        }

        let full_row_covered = stack_size - 1;

        for _ in 0..full_rows {
            for (edge, middle) in [
                ("┌───────┐", "┐"),
                ("│       │", "│"),
                ("│       │", "│"),
                ("│   ?   │", "│"),
                ("│       │", "│"),
                ("│       │", "│"),
                ("└───────┘", "┘"),
            ] {
                text.push_str(edge);
                text.push_str(&middle.repeat(full_row_covered));
                text.push('\n');
            }
        }

        let _ = write!(&mut text, "\ncards: {:<3}", cards_remaining);

        Paragraph::new(text).alignment(Alignment::Center)
    }

    fn create_my_hand_widget(game: &Game) -> Paragraph<'a> {
        let text = format!(
            "\n\n{}\nbet: {:<3}",
            Self::hand_to_card_art(game.my_hand()),
            game.bet()
        );

        Paragraph::new(text).alignment(Alignment::Center)
    }

    fn hand_to_card_art(hand: &Vec<Card>) -> String {
        if hand.is_empty() {
            return String::from("\n\n\n\n\n\n\n");
        }

        let mut text = String::new();

        let mut cards_art: Vec<CardArt> = Vec::new();

        for card in hand {
            cards_art.push(card.to_card_art());
        }

        for i in 0..cards_art[0].len() {
            for j in 0..cards_art.len() {
                text.push_str(&cards_art[j][i]);
            }

            text.push('\n');
        }

        text
    }
}
