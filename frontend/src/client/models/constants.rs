use crate::client::models::romans::*;
use crate::client::models::*;
use std::collections::HashMap;
use std::sync::LazyLock;

pub const ORIGIN_BOARD_INDEX: BoardIndex = BoardIndex {
    coordinate: ComplexNumber::ZERO,
    timeplane: 0,
};

pub const ROMANS_MAP_PIECES: LazyLock<HashMap<String, Vec<Piece>>> = LazyLock::new(|| {
    HashMap::from([
        (
            POMPEY.to_string(),
            vec![Piece {
                location: Location {
                    province: POM.clone(),
                    provincial_spot: POM.clone(),
                    board_index: ORIGIN_BOARD_INDEX,
                },
                unit_type: UnitType::Army,
            }],
        ),
        (
            CATO.to_string(),
            vec![Piece {
                location: Location {
                    province: CAT.clone(),
                    provincial_spot: CAT.clone(),
                    board_index: ORIGIN_BOARD_INDEX,
                },
                unit_type: UnitType::Army,
            }],
        ),
    ])
});

pub const ROMANS_MAP: LazyLock<GameState> = LazyLock::new(|| GameState {
    turn: 1,
    required_retreats: Vec::new(),
    timeplanes: vec![HashMap::from([(
        ComplexNumber::ZERO,
        Board {
            board_index: ORIGIN_BOARD_INDEX,
            parent: None,
            pieces: ROMANS_MAP_PIECES.clone(),
            original_pieces: ROMANS_MAP_PIECES.clone(),
            centres: HashMap::from([
                (POM.clone(), POMPEY.to_string()),
                (CAT.clone(), CATO.to_string()),
            ]),
            children: Vec::new(),
            is_active: true,
        },
    )])],
    limbo: Vec::new(),
    game_state: Phase::Moves,
    moves: Vec::new(),
    supports: Vec::new(),
    convoys: Vec::new(),
});
