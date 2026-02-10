use rand::{RngExt, SeedableRng};

const GRID_SIZE: usize = 3;
const TOTAL_SIZE: usize = GRID_SIZE * GRID_SIZE;

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
enum Card {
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

enum GameError {
    NotFoundInGrid(Card),
    CannotMoveLeft(Card),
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

        for _ in 0..GRID_SIZE * 10 {
            let x = rng.random_range(..GRID_SIZE);
            let y = rng.random_range(..GRID_SIZE);
            cards.swap(x, y);
        }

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

        for _ in 0..GRID_SIZE * 100 {
            let x = rng.random_range(..TOTAL_SIZE);
            let y = rng.random_range(..TOTAL_SIZE);
            cards.swap(x, y);
        }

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

    fn print(&self) {
        for cards in self.board.chunks(GRID_SIZE) {
            for card in cards {
                print!("{:2}", *card as usize + 1);
            }
            println!();
        }
    }

    fn get_index_of_card(&self, card: Card) -> Option<usize> {
        self.board
            .iter()
            .enumerate()
            .filter(|(index, curr_card)| card == **curr_card)
            .next()
            .and_then(|(index, _)| Some(index))
    }

    fn move_card_left(&mut self, card: Card) -> Result<(), GameError> {
        let Some(index) = self.get_index_of_card(card) else {
            return Err(GameError::NotFoundInGrid(card));
        };

        // If this card can move left, move it
        if let Some(left_index) = get_left_index(index)
            && let Some(left_card) = self.board.get_mut(left_index)
        {
            *left_card = card;
            return Ok(());
        };

        // Card cannot move left
        return Err(GameError::CannotMoveLeft(card));
    }

    fn apply_command(&mut self, command: GameAction) -> Result<(), GameError> {
        match command {
            GameAction::MoveLeft(card) => self.move_card_left(card),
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
    (TOTAL_SIZE - GRID_SIZE..GRID_SIZE).contains(&index)
}

#[cfg(test)]
mod test {
    use super::{Card, GameAction, State};

    #[test]
    fn test_create_deck() {
        let state = State::from_seed(12345);
        state.print();

        #[rustfmt::skip]
        assert_eq!(
            state.board,
            [ Card::Four, Card::Three, Card::Two,
              Card::One,  Card::Seven, Card::Six,
              Card::Five, Card::Eight, Card::Nine
            ]
        );

        let actions = state.get_actions();

        #[rustfmt::skip]
        assert_eq!(
            actions,
            vec![
                // Four
                GameAction::MoveRight(Card::Four),
                GameAction::MoveDown(Card::Four),
                // Three
                GameAction::MoveRight(Card::Three),
                // Two cannot move
                // One cannot move
                // Seven
                GameAction::MoveLeft(Card::Seven),
                GameAction::MoveRight(Card::Seven),
                GameAction::MoveUp(Card::Seven),
                // Six
                GameAction::MoveUp(Card::Six),
                // Five
                GameAction::MoveUp(Card::Five),
                // Eight
                GameAction::MoveLeft(Card::Eight),
                GameAction::MoveUp(Card::Eight),
                // Nine
                GameAction::MoveLeft(Card::Nine),
                GameAction::MoveUp(Card::Nine),
            ]
        );
    }
}
