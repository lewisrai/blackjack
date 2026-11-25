use std::fmt::Write;

pub const DECK_SIZE: usize = 52;

pub type CardArt = [String; 7];

#[derive(Clone, Debug)]
pub enum Suit {
    Club,
    Diamond,
    Heart,
    Spade,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Rank {
    Ace,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
}

#[derive(Debug)]
pub struct Card {
    suit: Suit,
    rank: Rank,
    hidden: bool,
}

impl Card {
    pub fn new(suit: Suit, rank: Rank) -> Self {
        Self {
            suit,
            rank,
            hidden: false,
        }
    }

    pub fn hide(&mut self) {
        self.hidden = true;
    }

    pub fn is_ace(&self) -> bool {
        self.rank == Rank::Ace
    }

    pub fn show(&mut self) {
        self.hidden = false;
    }

    pub fn value(&self) -> i32 {
        match self.rank {
            Rank::Ace => 11,
            Rank::Two => 2,
            Rank::Three => 3,
            Rank::Four => 4,
            Rank::Five => 5,
            Rank::Six => 6,
            Rank::Seven => 7,
            Rank::Eight => 8,
            Rank::Nine => 9,
            Rank::Ten | Rank::Jack | Rank::Queen | Rank::King => 10,
        }
    }

    pub fn to_card_art(&self) -> CardArt {
        let mut text: CardArt = [
            String::from("┌───────┐"),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::from("└───────┘"),
        ];

        if self.hidden {
            text[1].push_str("│       │");
            text[2].push_str("│       │");
            text[3].push_str("│   ?   │");
            text[4].push_str("│       │");
            text[5].push_str("│       │");

            return text;
        }

        let suit_icon = match self.suit {
            Suit::Club => "♣",
            Suit::Diamond => "♦",
            Suit::Heart => "♥",
            Suit::Spade => "♠",
        };

        match self.rank {
            Rank::Ace => {
                text[1].push_str("│A      │");
                text[2].push_str("│       │");
                let _ = write!(&mut text[3], "│   {}   │", suit_icon);
                text[4].push_str("│       │");
                text[5].push_str("│      A│");
            }
            Rank::Two => {
                text[1].push_str("│2      │");
                let _ = write!(&mut text[2], "│   {}   │", suit_icon);
                text[3].push_str("│       │");
                let _ = write!(&mut text[4], "│   {}   │", suit_icon);
                text[5].push_str("│      2│");
            }
            Rank::Three => {
                text[1].push_str("│3      │");
                let _ = write!(&mut text[2], "│   {}   │", suit_icon);
                let _ = write!(&mut text[3], "│   {}   │", suit_icon);
                let _ = write!(&mut text[4], "│   {}   │", suit_icon);
                text[5].push_str("│      3│");
            }
            Rank::Four => {
                text[1].push_str("│4      │");
                let _ = write!(&mut text[2], "│  {} {}  │", suit_icon, suit_icon);
                text[3].push_str("│       │");
                let _ = write!(&mut text[4], "│  {} {}  │", suit_icon, suit_icon);
                text[5].push_str("│      4│");
            }
            Rank::Five => {
                text[1].push_str("│5      │");
                let _ = write!(&mut text[2], "│  {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[3], "│   {}   │", suit_icon);
                let _ = write!(&mut text[4], "│  {} {}  │", suit_icon, suit_icon);
                text[5].push_str("│      5│");
            }
            Rank::Six => {
                text[1].push_str("│6      │");
                let _ = write!(&mut text[2], "│  {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[3], "│  {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[4], "│  {} {}  │", suit_icon, suit_icon);
                text[5].push_str("│      6│");
            }
            Rank::Seven => {
                let _ = write!(&mut text[1], "│7 {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[2], "│   {}   │", suit_icon);
                text[3].push_str("│       │");
                let _ = write!(&mut text[4], "│  {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[5], "│  {} {} 7│", suit_icon, suit_icon);
            }
            Rank::Eight => {
                let _ = write!(&mut text[1], "│8 {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[2], "│  {} {}  │", suit_icon, suit_icon);
                text[3].push_str("│       │");
                let _ = write!(&mut text[4], "│  {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[5], "│  {} {} 8│", suit_icon, suit_icon);
            }
            Rank::Nine => {
                let _ = write!(&mut text[1], "│9 {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[2], "│  {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[3], "│   {}   │", suit_icon);
                let _ = write!(&mut text[4], "│  {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[5], "│  {} {} 9│", suit_icon, suit_icon);
            }
            Rank::Ten => {
                let _ = write!(&mut text[1], "│1 {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[2], "│0 {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[3], "│  {} {}  │", suit_icon, suit_icon);
                let _ = write!(&mut text[4], "│  {} {} 1│", suit_icon, suit_icon);
                let _ = write!(&mut text[5], "│  {} {} 0│", suit_icon, suit_icon);
            }
            Rank::Jack => {
                text[1].push_str("│J      │");
                let _ = write!(&mut text[2], "│ {}     │", suit_icon);
                text[3].push_str("│       │");
                let _ = write!(&mut text[4], "│     {} │", suit_icon);
                text[5].push_str("│      J│");
            }
            Rank::Queen => {
                text[1].push_str("│Q      │");
                let _ = write!(&mut text[2], "│ {}     │", suit_icon);
                text[3].push_str("│       │");
                let _ = write!(&mut text[4], "│     {} │", suit_icon);
                text[5].push_str("│      Q│");
            }
            Rank::King => {
                text[1].push_str("│K      │");
                let _ = write!(&mut text[2], "│ {}     │", suit_icon);
                text[3].push_str("│       │");
                let _ = write!(&mut text[4], "│     {} │", suit_icon);
                text[5].push_str("│      K│");
            }
        }

        text
    }

    pub fn generate_deck(number_of_decks: usize) -> Vec<Card> {
        let suits = [Suit::Diamond, Suit::Heart, Suit::Club, Suit::Spade];
        let ranks = [
            Rank::Ace,
            Rank::Two,
            Rank::Three,
            Rank::Four,
            Rank::Five,
            Rank::Six,
            Rank::Seven,
            Rank::Eight,
            Rank::Nine,
            Rank::Ten,
            Rank::Jack,
            Rank::Queen,
            Rank::King,
        ];

        let mut deck = Vec::new();

        for suit in &suits {
            for rank in &ranks {
                for _ in 0..number_of_decks {
                    deck.push(Card::new(suit.clone(), rank.clone()));
                }
            }
        }

        deck
    }
}
