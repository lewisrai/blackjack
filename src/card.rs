pub const DECK_SIZE: usize = 52;

pub type CardAsString = [String; 7];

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

    pub fn show(&mut self) {
        self.hidden = false;
    }

    pub fn is_ace(&self) -> bool {
        self.rank == Rank::Ace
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

    pub fn to_string_array(&self) -> [String; 7] {
        let mut text: CardAsString = [
            "┌───────┐".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "".to_string(),
            "└───────┘".to_string(),
        ];

        if self.hidden {
            text[1] = "│       │".to_string();
            text[2] = "│       │".to_string();
            text[3] = "│   ?   │".to_string();
            text[4] = "│       │".to_string();
            text[5] = "│       │".to_string();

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
                text[1] = "│A      │".to_string();
                text[2] = "│       │".to_string();
                text[3] = format!("│   {}   │", suit_icon);
                text[4] = "│       │".to_string();
                text[5] = "│      A│".to_string();
            }
            Rank::Two => {
                text[1] = "│2      │".to_string();
                text[2] = format!("│   {}   │", suit_icon);
                text[3] = "│       │".to_string();
                text[4] = format!("│   {}   │", suit_icon);
                text[5] = "│      2│".to_string();
            }
            Rank::Three => {
                text[1] = "│3      │".to_string();
                text[2] = format!("│   {}   │", suit_icon);
                text[3] = format!("│   {}   │", suit_icon);
                text[4] = format!("│   {}   │", suit_icon);
                text[5] = "│      3│".to_string();
            }
            Rank::Four => {
                text[1] = "│4      │".to_string();
                text[2] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[3] = "│       │".to_string();
                text[4] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[5] = "│      4│".to_string();
            }
            Rank::Five => {
                text[1] = "│5      │".to_string();
                text[2] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[3] = format!("│   {}   │", suit_icon);
                text[4] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[5] = "│      5│".to_string();
            }
            Rank::Six => {
                text[1] = "│6      │".to_string();
                text[2] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[3] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[4] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[5] = "│      6│".to_string();
            }
            Rank::Seven => {
                text[1] = format!("│7 {} {}  │", suit_icon, suit_icon);
                text[2] = format!("│   {}   │", suit_icon);
                text[3] = "│       │".to_string();
                text[4] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[5] = format!("│  {} {} 7│", suit_icon, suit_icon);
            }
            Rank::Eight => {
                text[1] = format!("│8 {} {}  │", suit_icon, suit_icon);
                text[2] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[3] = "│       │".to_string();
                text[4] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[5] = format!("│  {} {} 8│", suit_icon, suit_icon);
            }
            Rank::Nine => {
                text[1] = format!("│9 {} {}  │", suit_icon, suit_icon);
                text[2] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[3] = format!("│   {}   │", suit_icon);
                text[4] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[5] = format!("│  {} {} 9│", suit_icon, suit_icon);
            }
            Rank::Ten => {
                text[1] = format!("│1 {} {}  │", suit_icon, suit_icon);
                text[2] = format!("│0 {} {}  │", suit_icon, suit_icon);
                text[3] = format!("│  {} {}  │", suit_icon, suit_icon);
                text[4] = format!("│  {} {} 1│", suit_icon, suit_icon);
                text[5] = format!("│  {} {} 0│", suit_icon, suit_icon);
            }
            Rank::Jack => {
                text[1] = "│J      │".to_string();
                text[2] = format!("│ {}     │", suit_icon);
                text[3] = "│       │".to_string();
                text[4] = format!("│     {} │", suit_icon);
                text[5] = "│      J│".to_string();
            }
            Rank::Queen => {
                text[1] = "│Q      │".to_string();
                text[2] = format!("│ {}     │", suit_icon);
                text[3] = "│       │".to_string();
                text[4] = format!("│     {} │", suit_icon);
                text[5] = "│      Q│".to_string();
            }
            Rank::King => {
                text[1] = "│K      │".to_string();
                text[2] = format!("│ {}     │", suit_icon);
                text[3] = "│       │".to_string();
                text[4] = format!("│     {} │", suit_icon);
                text[5] = "│      K│".to_string();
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
