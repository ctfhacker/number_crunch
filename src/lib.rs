#![allow(dead_code)]

use rand::{SeedableRng, prelude::SliceRandom};
use std::fmt::Display;

const GRID_SIZE: usize = 3;
const TOTAL_SIZE: usize = GRID_SIZE * GRID_SIZE;

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub enum Card {
    Empty,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
}

#[derive(Debug, PartialEq, PartialOrd)]
pub enum GameAction {
    Left(Card),
    Right(Card),
    Up(Card),
    Down(Card),
}

#[derive(Debug, PartialEq, PartialOrd)]
pub enum GameError {
    NotFoundInGrid(Card),
    NoLeftCardFound(Card),
    NoRightCardFound(Card),
    NoUpCardFound(Card),
    NoDownCardFound(Card),
    InvalidMoveToLeft(Card),
    InvalidMoveToRight(Card),
    InvalidMoveToUp(Card),
    InvalidMoveToDown(Card),
}

pub struct CardWithNeighbors<'a> {
    current: Option<&'a mut Card>,
    left: Option<&'a mut Card>,
    right: Option<&'a mut Card>,
    up: Option<&'a mut Card>,
    down: Option<&'a mut Card>,
}

#[derive(Debug)]
pub struct State {
    pub board: [Card; TOTAL_SIZE],
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    pub fn new() -> Self {
        let mut cards = [
            Card::One,
            Card::Two,
            Card::Three,
            Card::Four,
            Card::Five,
            Card::Six,
            Card::Seven,
            Card::Eight,
            Card::Nine,
        ];

        // Shuffle the deck
        let mut rng = rand::rng();
        cards.shuffle(&mut rng);

        Self { board: cards }
    }

    pub fn from_seed(seed: u64) -> Self {
        let mut cards = [
            Card::One,
            Card::Two,
            Card::Three,
            Card::Four,
            Card::Five,
            Card::Six,
            Card::Seven,
            Card::Eight,
            Card::Nine,
        ];

        // Shuffle the deck
        let mut rng = rand::rngs::SmallRng::seed_from_u64(seed);
        cards.shuffle(&mut rng);

        Self { board: cards }
    }

    pub fn get_actions(&self) -> Vec<GameAction> {
        let mut results = Vec::new();

        for (index, card) in self.board.iter().enumerate() {
            if let Some(left_index) = get_left_index(index)
                && let Some(left_card) = self.board.get(left_index)
                && card > left_card
            {
                results.push(GameAction::Left(*card));
            }

            if let Some(right_index) = get_right_index(index)
                && let Some(right_card) = self.board.get(right_index)
                && card > right_card
            {
                results.push(GameAction::Right(*card));
            }

            if let Some(up_index) = get_up_index(index)
                && let Some(up_card) = self.board.get(up_index)
                && card > up_card
            {
                results.push(GameAction::Up(*card));
            }

            if let Some(down_index) = get_down_index(index)
                && let Some(down_card) = self.board.get(down_index)
                && card > down_card
            {
                results.push(GameAction::Down(*card));
            }
        }

        results
    }

    fn get_index_of_card(&self, card: Card) -> Option<usize> {
        self.board
            .iter()
            .enumerate()
            .find(|(_index, curr_card)| card == **curr_card)
            .map(|(index, _card)| index)
    }

    fn get_card_with_left_mut(&mut self, card: Card) -> Result<CardWithNeighbors<'_>, GameError> {
        let Some(index) = self.get_index_of_card(card) else {
            return Err(GameError::NotFoundInGrid(card));
        };

        // If this card can move left, move it
        if let Some(left_index) = get_left_index(index)
            && let Ok([left, current]) = self.board.get_disjoint_mut([left_index, index])
        {
            return Ok(CardWithNeighbors {
                current: Some(current),
                left: Some(left),
                right: None,
                up: None,
                down: None,
            });
        }

        // Cannot
        Err(GameError::NoLeftCardFound(card))
    }

    fn get_card_with_right_mut(&mut self, card: Card) -> Result<CardWithNeighbors<'_>, GameError> {
        let Some(index) = self.get_index_of_card(card) else {
            return Err(GameError::NotFoundInGrid(card));
        };

        if let Some(right_index) = get_right_index(index)
            && let Ok([current, right]) = self.board.get_disjoint_mut([index, right_index])
        {
            return Ok(CardWithNeighbors {
                current: Some(current),
                left: None,
                right: Some(right),
                up: None,
                down: None,
            });
        }

        Err(GameError::NoRightCardFound(card))
    }

    fn get_card_with_up_mut(&mut self, card: Card) -> Result<CardWithNeighbors<'_>, GameError> {
        let Some(index) = self.get_index_of_card(card) else {
            return Err(GameError::NotFoundInGrid(card));
        };

        if let Some(up_index) = get_up_index(index)
            && let Ok([current, up]) = self.board.get_disjoint_mut([index, up_index])
        {
            return Ok(CardWithNeighbors {
                current: Some(current),
                left: None,
                right: None,
                up: Some(up),
                down: None,
            });
        }

        Err(GameError::NoUpCardFound(card))
    }

    fn get_card_with_down_mut(&mut self, card: Card) -> Result<CardWithNeighbors<'_>, GameError> {
        let Some(index) = self.get_index_of_card(card) else {
            return Err(GameError::NotFoundInGrid(card));
        };

        if let Some(down_index) = get_down_index(index)
            && let Ok([current, down]) = self.board.get_disjoint_mut([index, down_index])
        {
            return Ok(CardWithNeighbors {
                current: Some(current),
                left: None,
                right: None,
                up: None,
                down: Some(down),
            });
        }

        Err(GameError::NoDownCardFound(card))
    }

    fn move_card_left(&mut self, card: Card) -> Result<(), GameError> {
        let CardWithNeighbors {
            current: Some(current),
            left: Some(left),
            ..
        } = self.get_card_with_left_mut(card)?
        else {
            return Err(GameError::NoLeftCardFound(card));
        };

        // Game rules state that a lower number cannot overtake a higher one
        if *current < *left {
            return Err(GameError::InvalidMoveToLeft(card));
        }

        *left = card;
        *current = Card::Empty;
        Ok(())
    }

    fn move_card_right(&mut self, card: Card) -> Result<(), GameError> {
        let CardWithNeighbors {
            current: Some(current),
            right: Some(right),
            ..
        } = self.get_card_with_right_mut(card)?
        else {
            return Err(GameError::NoRightCardFound(card));
        };

        // Game rules state that a lower number cannot overtake a higher one
        if *current < *right {
            return Err(GameError::InvalidMoveToRight(card));
        }

        *right = card;
        *current = Card::Empty;
        Ok(())
    }

    fn move_card_up(&mut self, card: Card) -> Result<(), GameError> {
        let CardWithNeighbors {
            current: Some(current),
            up: Some(up),
            ..
        } = self.get_card_with_up_mut(card)?
        else {
            return Err(GameError::NoUpCardFound(card));
        };

        // Game rules state that a lower number cannot overtake a higher one
        if *current < *up {
            return Err(GameError::InvalidMoveToUp(card));
        }

        *up = card;
        *current = Card::Empty;
        Ok(())
    }

    fn move_card_down(&mut self, card: Card) -> Result<(), GameError> {
        let CardWithNeighbors {
            current: Some(current),
            down: Some(down),
            ..
        } = self.get_card_with_down_mut(card)?
        else {
            return Err(GameError::NoDownCardFound(card));
        };

        // Game rules state that a lower number cannot overtake a higher one
        if *current < *down {
            return Err(GameError::InvalidMoveToDown(card));
        }

        *down = card;
        *current = Card::Empty;
        Ok(())
    }

    pub fn apply_command(&mut self, command: GameAction) -> Result<(), GameError> {
        match command {
            GameAction::Left(card) => self.move_card_left(card),
            GameAction::Right(card) => self.move_card_right(card),
            _ => todo!(),
        }
    }
}

impl Display for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        for cards in self.board.chunks(GRID_SIZE) {
            for card in cards {
                if *card == Card::Empty {
                    write!(f, " X")?;
                } else {
                    write!(f, "{:2}", *card as usize)?;
                };
            }
            writeln!(f)?
        }

        Ok(())
    }
}

// Get the index of the card to the right (if there is one)
fn get_right_index(index: usize) -> Option<usize> {
    if is_right_edge(index) {
        None
    } else {
        Some(index + 1)
    }
}

// Get the index of the card to the left (if there is one)
fn get_left_index(index: usize) -> Option<usize> {
    if is_left_edge(index) {
        None
    } else {
        Some(index - 1)
    }
}

// Get the index of the card to above this one (if there is one)
fn get_up_index(index: usize) -> Option<usize> {
    if is_top_edge(index) {
        None
    } else {
        Some(index - GRID_SIZE)
    }
}

// Get the index of the card to above this one (if there is one)
fn get_down_index(index: usize) -> Option<usize> {
    if is_bottom_edge(index) {
        None
    } else {
        Some(index + GRID_SIZE)
    }
}

fn is_left_edge(index: usize) -> bool {
    index.is_multiple_of(GRID_SIZE)
}

fn is_right_edge(index: usize) -> bool {
    index % GRID_SIZE == (GRID_SIZE - 1)
}

fn is_top_edge(index: usize) -> bool {
    index < GRID_SIZE
}

fn is_bottom_edge(index: usize) -> bool {
    (TOTAL_SIZE - GRID_SIZE..TOTAL_SIZE).contains(&index)
}

#[cfg(test)]
mod test {
    use super::{Card, GameAction, GameError, State};
    const SEED: u64 = 1234;

    #[test]
    fn test_create_deck() {
        let state = State::from_seed(SEED);
        println!("{}", state);

        #[rustfmt::skip]
        let expected = concat!(
            " 6 4 9\n",
            " 3 1 8\n",
            " 7 2 5\n",
        );
        assert_eq!(format!("{state}"), expected);

        let actions = state.get_actions();

        assert_eq!(
            actions,
            vec![
                GameAction::Right(Card::Six),
                GameAction::Down(Card::Six),
                GameAction::Down(Card::Four),
                GameAction::Left(Card::Nine),
                GameAction::Down(Card::Nine),
                GameAction::Right(Card::Three),
                GameAction::Left(Card::Eight),
                GameAction::Down(Card::Eight),
                GameAction::Right(Card::Seven),
                GameAction::Up(Card::Seven),
                GameAction::Up(Card::Two),
                GameAction::Left(Card::Five)
            ]
        );
    }

    #[test]
    fn test_action_move_left() {
        let mut state = State::from_seed(SEED);

        assert_eq!(
            state.move_card_left(Card::One),
            Err(GameError::InvalidMoveToLeft(Card::One))
        );

        assert_eq!(state.move_card_left(Card::Nine), Ok(()));

        #[rustfmt::skip]
        let expected = concat!(
            " 6 9 X\n",
            " 3 1 8\n",
            " 7 2 5\n",
        );
        assert_eq!(format!("{state}"), expected);
    }

    #[test]
    fn test_action_move_right() {
        let mut state = State::from_seed(SEED);

        assert_eq!(
            state.move_card_right(Card::Nine),
            Err(GameError::NoRightCardFound(Card::Nine))
        );

        assert_eq!(
            state.move_card_right(Card::One),
            Err(GameError::InvalidMoveToRight(Card::One))
        );

        assert_eq!(state.move_card_right(Card::Three), Ok(()));

        #[rustfmt::skip]
        let expected = concat!(
            " 6 4 9\n",
            " X 3 8\n",
            " 7 2 5\n",
        );
        assert_eq!(format!("{state}"), expected);
    }

    #[test]
    fn test_action_move_up() {
        let mut state = State::from_seed(SEED);

        #[rustfmt::skip]
        let expected = concat!(
            " 6 4 9\n",
            " 3 1 8\n",
            " 7 2 5\n",
        );
        assert_eq!(format!("{state}"), expected);

        assert_eq!(
            state.move_card_up(Card::Nine),
            Err(GameError::NoUpCardFound(Card::Nine))
        );

        assert_eq!(
            state.move_card_up(Card::One),
            Err(GameError::InvalidMoveToUp(Card::One))
        );

        assert_eq!(state.move_card_up(Card::Seven), Ok(()));

        #[rustfmt::skip]
        let expected = concat!(
            " 6 4 9\n",
            " 7 1 8\n",
            " X 2 5\n",
        );
        assert_eq!(format!("{state}"), expected);

        assert_eq!(state.move_card_up(Card::Seven), Ok(()));
        #[rustfmt::skip]
        let expected = concat!(
            " 7 4 9\n",
            " X 1 8\n",
            " X 2 5\n",
        );
        assert_eq!(format!("{state}"), expected);
        assert_eq!(
            state.move_card_up(Card::Seven),
            Err(GameError::NoUpCardFound(Card::Seven))
        );
    }

    #[test]
    fn test_action_move_down() {
        let mut state = State::from_seed(SEED);

        #[rustfmt::skip]
        let expected = concat!(
            " 6 4 9\n",
            " 3 1 8\n",
            " 7 2 5\n",
        );
        assert_eq!(format!("{state}"), expected);

        assert_eq!(
            state.move_card_down(Card::Five),
            Err(GameError::NoDownCardFound(Card::Five))
        );

        assert_eq!(
            state.move_card_down(Card::One),
            Err(GameError::InvalidMoveToDown(Card::One))
        );

        assert_eq!(state.move_card_down(Card::Nine), Ok(()));
        #[rustfmt::skip]
        let expected = concat!(
            " 6 4 X\n",
            " 3 1 9\n",
            " 7 2 5\n",
        );
        assert_eq!(format!("{state}"), expected);

        assert_eq!(state.move_card_down(Card::Nine), Ok(()));
        #[rustfmt::skip]
        let expected = concat!(
            " 6 4 X\n",
            " 3 1 X\n",
            " 7 2 9\n",
        );
        assert_eq!(format!("{state}"), expected);
        assert_eq!(
            state.move_card_down(Card::Nine),
            Err(GameError::NoDownCardFound(Card::Nine))
        );
    }
}
