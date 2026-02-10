use rand::{SeedableRng, prelude::SliceRandom};
use std::fmt::Write;

const GRID_SIZE: usize = 3;
const TOTAL_SIZE: usize = GRID_SIZE * GRID_SIZE;

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
enum Card {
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
enum GameAction {
    MoveLeft(Card),
    MoveRight(Card),
    MoveUp(Card),
    MoveDown(Card),
}

#[derive(Debug, PartialEq, PartialOrd)]
enum GameError {
    NotFoundInGrid(Card),
    NoLeftCardFound(Card),
    NoRightCardFound(Card),
    InvalidMoveToLeft(Card),
    InvalidMoveToRight(Card),
}

struct CardWithNeighbors<'a> {
    current: Option<&'a mut Card>,
    left: Option<&'a mut Card>,
    right: Option<&'a mut Card>,
    up: Option<&'a mut Card>,
    down: Option<&'a mut Card>,
}

#[derive(Debug)]
struct State {
    board: [Card; TOTAL_SIZE],
}

impl State {
    fn new() -> Self {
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

    fn from_seed(seed: u64) -> Self {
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

    fn get_actions(&self) -> Vec<GameAction> {
        let mut results = Vec::new();

        for (index, card) in self.board.iter().enumerate() {
            if let Some(left_index) = get_left_index(index)
                && let Some(left_card) = self.board.get(left_index)
                && card > left_card
            {
                results.push(GameAction::MoveLeft(*card));
            }

            if let Some(right_index) = get_right_index(index)
                && let Some(right_card) = self.board.get(right_index)
                && card > right_card
            {
                results.push(GameAction::MoveRight(*card));
            }

            if let Some(up_index) = get_up_index(index)
                && let Some(up_card) = self.board.get(up_index)
                && card > up_card
            {
                results.push(GameAction::MoveUp(*card));
            }

            if let Some(down_index) = get_down_index(index)
                && let Some(down_card) = self.board.get(down_index)
                && card > down_card
            {
                results.push(GameAction::MoveDown(*card));
            }
        }

        results
    }

    fn to_string(&self) -> String {
        let mut result = String::new();

        for cards in self.board.chunks(GRID_SIZE) {
            for card in cards {
                if *card == Card::Empty {
                    write!(result, " X");
                } else {
                    write!(result, "{:2}", *card as usize);
                };
            }
            writeln!(result);
        }

        result
    }

    fn get_index_of_card(&self, card: Card) -> Option<usize> {
        self.board
            .iter()
            .enumerate()
            .filter(|(_index, curr_card)| card == **curr_card)
            .next()
            .and_then(|(index, _card)| Some(index))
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
        return Err(GameError::NoLeftCardFound(card));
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

    fn apply_command(&mut self, command: GameAction) -> Result<(), GameError> {
        match command {
            GameAction::MoveLeft(card) => self.move_card_left(card),
            GameAction::MoveRight(card) => self.move_card_right(card),
            _ => todo!(),
        }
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
    index % GRID_SIZE == 0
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
        println!("{}", state.to_string());

        #[rustfmt::skip]
        let expected = concat!(
            " 6 4 9\n",
            " 3 1 8\n",
            " 7 2 5\n",
        );
        assert_eq!(state.to_string(), expected);

        let actions = state.get_actions();

        assert_eq!(
            actions,
            vec![
                GameAction::MoveRight(Card::Six),
                GameAction::MoveDown(Card::Six),
                GameAction::MoveDown(Card::Four),
                GameAction::MoveLeft(Card::Nine),
                GameAction::MoveDown(Card::Nine),
                GameAction::MoveRight(Card::Three),
                GameAction::MoveLeft(Card::Eight),
                GameAction::MoveDown(Card::Eight),
                GameAction::MoveRight(Card::Seven),
                GameAction::MoveUp(Card::Seven),
                GameAction::MoveUp(Card::Two),
                GameAction::MoveLeft(Card::Five)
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
        assert_eq!(state.to_string(), expected);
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
        assert_eq!(state.to_string(), expected);
    }
}
