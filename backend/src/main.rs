use axum::{
    Json, Router,
    extract::{Query, State},
    http::Method,
    http::header::CONTENT_TYPE,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};
use tower_http::cors::{Any, CorsLayer};

const BOARD_SIZE: usize = 8;

// Piece representation:
// 0 = empty square
// 1 = red man (player 1)
// 2 = black man (player 2)
// 3 = red king (player 1)
// 4 = black king (player 2)
type Board = [[i32; BOARD_SIZE]; BOARD_SIZE];

#[derive(Clone, Debug, PartialEq)]
enum Player {
    Red = 1,
    Black = 2,
}

impl Player {
    fn from_i32(val: i32) -> Option<Self> {
        match val {
            1 => Some(Player::Red),
            2 => Some(Player::Black),
            _ => None,
        }
    }

    fn opposite(&self) -> Self {
        match self {
            Player::Red => Player::Black,
            Player::Black => Player::Red,
        }
    }
}
/*
#[derive(Clone, Debug, PartialEq)]
enum GameResult {
    InProgress,
    RedWins,
    BlackWins,
    Draw,
}*/
#[derive(Clone, Serialize, Deserialize, Debug)]
struct GameState {
    board: Board,
    current_player: i32,
    must_capture_from: Option<(usize, usize)>, // Position that must continue capturing
    game_result: String,                       // "in_progress", "red_wins", "black_wins", "draw"
    move_count: u32,
    red_pieces: u32,
    black_pieces: u32,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
struct MoveRequest {
    from: [usize; 2],
    to: [usize; 2],
}

#[derive(Clone, Serialize, Deserialize, Debug)]
struct MoveResponse {
    success: bool,
    message: String,
    game_state: GameState,
}

#[derive(Clone)]
struct AppState {
    game: Arc<Mutex<CheckersGame>>,
}

struct CheckersGame {
    state: GameState,
}

impl CheckersGame {
    fn new() -> Self {
        let mut board = [[0; BOARD_SIZE]; BOARD_SIZE];

        // Initialize red pieces (player 1) on top rows (0, 1, 2)
        for row in 0..3 {
            for col in 0..BOARD_SIZE {
                if Self::is_dark_square(row, col) {
                    board[row][col] = 1; // Red man
                }
            }
        }

        // Initialize black pieces (player 2) on bottom rows (5, 6, 7)
        for row in 5..BOARD_SIZE {
            for col in 0..BOARD_SIZE {
                if Self::is_dark_square(row, col) {
                    board[row][col] = 2; // Black man
                }
            }
        }

        Self {
            state: GameState {
                board,
                current_player: 1, // Red starts
                must_capture_from: None,
                game_result: "in_progress".to_string(),
                move_count: 0,
                red_pieces: 12,
                black_pieces: 12,
            },
        }
    }

    fn is_dark_square(row: usize, col: usize) -> bool {
        (row + col) % 2 == 1
    }

    fn is_valid_position(row: usize, col: usize) -> bool {
        row < BOARD_SIZE && col < BOARD_SIZE
    }

    fn get_piece_player(piece: i32) -> Option<Player> {
        match piece {
            1 | 3 => Some(Player::Red),
            2 | 4 => Some(Player::Black),
            _ => None,
        }
    }

    fn is_king(piece: i32) -> bool {
        piece == 3 || piece == 4
    }

    fn make_king(piece: i32) -> i32 {
        match piece {
            1 => 3, // Red man -> Red king
            2 => 4, // Black man -> Black king
            _ => piece,
        }
    }

    fn get_all_captures_for_player(
        &self,
        player: Player,
    ) -> Vec<((usize, usize), Vec<(usize, usize)>)> {
        let mut all_captures = vec![];

        let value = Some(player);
        for row in 0..BOARD_SIZE {
            for col in 0..BOARD_SIZE {
                let piece = self.state.board[row][col];
                if Self::get_piece_player(piece) == value {
                    let captures = self.get_captures_from_position((row, col), piece);
                    if !captures.is_empty() {
                        all_captures.push(((row, col), captures));
                    }
                }
            }
        }

        all_captures
    }

    fn get_state(&self) -> GameState {
        self.state.clone()
    }

    fn get_captures_from_position(&self, pos: (usize, usize), piece: i32) -> Vec<(usize, usize)> {
        let mut captures = vec![];
        let directions = if Self::is_king(piece) {
            vec![(-2, -2), (-2, 2), (2, -2), (2, 2)]
        } else {
            let player = Self::get_piece_player(piece).unwrap();
            let forward = match player {
                Player::Red => 2,
                Player::Black => -2,
            };
            vec![(forward, -2), (forward, 2)]
        };

        for (row_delta, col_delta) in directions {
            let new_row = pos.0 as i32 + row_delta;
            let new_col = pos.1 as i32 + col_delta;

            if new_row >= 0
                && new_row < BOARD_SIZE as i32
                && new_col >= 0
                && new_col < BOARD_SIZE as i32
            {
                let new_pos = (new_row as usize, new_col as usize);

                if self.state.board[new_pos.0][new_pos.1] == 0
                    && Self::is_dark_square(new_pos.0, new_pos.1)
                {
                    // Check if there's an opponent piece to capture
                    let middle_row = (pos.0 as i32 + new_row) / 2;
                    let middle_col = (pos.1 as i32 + new_col) / 2;
                    let middle_piece = self.state.board[middle_row as usize][middle_col as usize];

                    if middle_piece != 0 {
                        let middle_player = Self::get_piece_player(middle_piece);
                        let piece_player = Self::get_piece_player(piece);

                        if middle_player != piece_player {
                            captures.push(new_pos);
                        }
                    }
                }
            }
        }

        captures
    }

    fn get_regular_moves_from_position(
        &self,
        pos: (usize, usize),
        piece: i32,
    ) -> Vec<(usize, usize)> {
        let mut moves = vec![];
        let directions = if Self::is_king(piece) {
            vec![(-1, -1), (-1, 1), (1, -1), (1, 1)]
        } else {
            let player = Self::get_piece_player(piece).unwrap();
            let forward = match player {
                Player::Red => 1,
                Player::Black => -1,
            };
            vec![(forward, -1), (forward, 1)]
        };

        for (row_delta, col_delta) in directions {
            let new_row = pos.0 as i32 + row_delta;
            let new_col = pos.1 as i32 + col_delta;

            if new_row >= 0
                && new_row < BOARD_SIZE as i32
                && new_col >= 0
                && new_col < BOARD_SIZE as i32
            {
                let new_pos = (new_row as usize, new_col as usize);

                if self.state.board[new_pos.0][new_pos.1] == 0
                    && Self::is_dark_square(new_pos.0, new_pos.1)
                {
                    moves.push(new_pos);
                }
            }
        }

        moves
    }

    fn player_has_moves(&self, player: Player) -> bool {
        for row in 0..BOARD_SIZE {
            for col in 0..BOARD_SIZE {
                let piece = self.state.board[row][col];
                if Self::get_piece_player(piece) == Some(player.clone()) {
                    if !self.get_legal_moves_from_position((row, col)).is_empty() {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn check_game_end(&mut self) {
        // Check if current player has any moves
        let current_player = Player::from_i32(self.state.current_player).unwrap();
        let has_moves = self.player_has_moves(current_player.clone());

        if !has_moves {
            // Current player cannot move, opponent wins
            self.state.game_result = match current_player.opposite() {
                Player::Red => "red_wins".to_string(),
                Player::Black => "black_wins".to_string(),
            };
            return;
        }

        // Check for piece count victory
        if self.state.red_pieces == 0 {
            self.state.game_result = "black_wins".to_string();
        } else if self.state.black_pieces == 0 {
            self.state.game_result = "red_wins".to_string();
        }

        // Check for draw by repetition (simplified: too many moves)
        if self.state.move_count > 200 {
            self.state.game_result = "draw".to_string();
        }
    }

    fn end_turn(&mut self) {
        self.state.must_capture_from = None;
        self.state.current_player = match Player::from_i32(self.state.current_player).unwrap() {
            Player::Red => Player::Black as i32,
            Player::Black => Player::Red as i32,
        };

        self.check_game_end();
    }

    fn try_move(&mut self, from: (usize, usize), to: (usize, usize)) -> (bool, String) {
        // Basic validation
        if self.state.game_result != "in_progress" {
            return (false, "Game is already over".to_string());
        }

        if !Self::is_valid_position(from.0, from.1) || !Self::is_valid_position(to.0, to.1) {
            return (false, "Invalid board position".to_string());
        }

        if !Self::is_dark_square(from.0, from.1) || !Self::is_dark_square(to.0, to.1) {
            return (false, "Moves must be on dark squares".to_string());
        }

        let piece = self.state.board[from.0][from.1];
        if piece == 0 {
            return (false, "No piece at source position".to_string());
        }

        let piece_player = Self::get_piece_player(piece);
        let current_player = Player::from_i32(self.state.current_player).unwrap();

        if piece_player != Some(current_player.clone()) {
            return (
                false,
                format!(
                    "Not your piece! It's {}'s turn",
                    if current_player == Player::Red {
                        "Red"
                    } else {
                        "Black"
                    }
                ),
            );
        }

        if self.state.board[to.0][to.1] != 0 {
            return (false, "Destination square is occupied".to_string());
        }

        // Check if we must continue capturing with a specific piece
        if let Some((must_row, must_col)) = self.state.must_capture_from {
            if from != (must_row, must_col) {
                return (
                    false,
                    format!(
                        "You must continue capturing with the piece at ({}, {})",
                        must_row, must_col
                    ),
                );
            }
        }

        // Calculate move type
        let row_diff = to.0 as i32 - from.0 as i32;
        let col_diff = to.1 as i32 - from.1 as i32;
        let abs_row_diff = row_diff.abs();
        let abs_col_diff = col_diff.abs();

        // Determine if this is a regular move or capture
        let is_capture = abs_row_diff == 2 && abs_col_diff == 2;
        let is_regular_move = abs_row_diff == 1 && abs_col_diff == 1;

        if !is_capture && !is_regular_move {
            return (false, "Invalid move distance".to_string());
        }

        // Check direction constraints for men (not kings)
        if !Self::is_king(piece) {
            let forward_direction = match current_player.clone() {
                Player::Red => 1,    // Red moves down (increasing row)
                Player::Black => -1, // Black moves up (decreasing row)
            };

            if is_regular_move && row_diff != forward_direction {
                return (false, "Regular pieces can only move forward".to_string());
            }

            if is_capture && row_diff != 2 * forward_direction {
                return (false, "Regular pieces can only capture forward".to_string());
            }
        }

        // Check for forced captures
        let available_captures = self.get_all_captures_for_player(current_player.clone());
        if !available_captures.is_empty() && !is_capture {
            return (
                false,
                "You must make a capture when one is available".to_string(),
            );
        }

        if is_capture {
            let middle_row = (from.0 + to.0) / 2;
            let middle_col = (from.1 + to.1) / 2;
            let captured_piece = self.state.board[middle_row][middle_col];

            if captured_piece == 0 {
                return (false, "No piece to capture".to_string());
            }

            let captured_player = Self::get_piece_player(captured_piece);
            if captured_player == Some(current_player.clone()) {
                return (false, "Cannot capture your own piece".to_string());
            }

            // Execute capture
            self.execute_capture(from, to, (middle_row, middle_col));

            // Check for additional captures with the same piece
            let moved_piece = self.state.board[to.0][to.1];
            let additional_captures = self.get_captures_from_position(to, moved_piece);

            if !additional_captures.is_empty() && !Self::is_king(moved_piece) {
                // Must continue capturing (only applies to pieces that weren't just promoted)
                self.state.must_capture_from = Some(to);
                return (
                    true,
                    "Capture made! You must continue capturing with the same piece".to_string(),
                );
            } else {
                // Turn ends
                self.end_turn();
                return (true, "Capture completed".to_string());
            }
        } else {
            // Regular move
            self.execute_regular_move(from, to);
            self.end_turn();
            return (true, "Move completed".to_string());
        }
    }

    fn execute_regular_move(&mut self, from: (usize, usize), to: (usize, usize)) {
        let mut piece = self.state.board[from.0][from.1];
        self.state.board[from.0][from.1] = 0;

        // Check for promotion
        let should_promote = match Self::get_piece_player(piece).unwrap() {
            Player::Red => to.0 == BOARD_SIZE - 1, // Red reaches bottom
            Player::Black => to.0 == 0,            // Black reaches top
        };

        if should_promote && !Self::is_king(piece) {
            piece = Self::make_king(piece);
        }

        self.state.board[to.0][to.1] = piece;
        self.state.move_count += 1;
    }

    fn execute_capture(
        &mut self,
        from: (usize, usize),
        to: (usize, usize),
        captured_pos: (usize, usize),
    ) {
        let mut piece = self.state.board[from.0][from.1];
        let captured_piece = self.state.board[captured_pos.0][captured_pos.1];

        // Remove pieces
        self.state.board[from.0][from.1] = 0;
        self.state.board[captured_pos.0][captured_pos.1] = 0;

        // Update piece counts
        match Self::get_piece_player(captured_piece).unwrap() {
            Player::Red => self.state.red_pieces -= 1,
            Player::Black => self.state.black_pieces -= 1,
        }

        // Check for promotion before placing piece
        let should_promote = match Self::get_piece_player(piece).unwrap() {
            Player::Red => to.0 == BOARD_SIZE - 1,
            Player::Black => to.0 == 0,
        };

        if should_promote && !Self::is_king(piece) {
            piece = Self::make_king(piece);
        }

        self.state.board[to.0][to.1] = piece;
        self.state.move_count += 1;
    }

    fn get_legal_moves_from_position(&self, pos: (usize, usize)) -> Vec<(usize, usize)> {
        let piece = self.state.board[pos.0][pos.1];
        if piece == 0 {
            return vec![];
        }

        let piece_player = Self::get_piece_player(piece);
        let current_player = Player::from_i32(self.state.current_player).unwrap();

        if piece_player != Some(current_player.clone()) {
            return vec![];
        }

        // If we must continue capturing, only allow captures from the specified position
        if let Some(must_capture_pos) = self.state.must_capture_from {
            if pos != must_capture_pos {
                return vec![];
            }
            return self.get_captures_from_position(pos, piece);
        }

        // Check if any captures are available for this player
        let available_captures = self.get_all_captures_for_player(current_player.clone());
        if !available_captures.is_empty() {
            // Must capture, only return captures from this position
            return self.get_captures_from_position(pos, piece);
        }

        // No forced captures, return regular moves
        self.get_regular_moves_from_position(pos, piece)
    }
}

#[tokio::main]
async fn main() {
    let app_state = AppState {
        game: Arc::new(Mutex::new(CheckersGame::new())),
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([CONTENT_TYPE]);

    let app = Router::new()
        .route("/state", get(get_game_state))
        .route("/move", post(make_move))
        .route("/reset", post(reset_game))
        .route("/legal_moves", get(get_legal_moves))
        .layer(cors)
        .with_state(app_state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("🏁 Checkers backend running on http://{}", addr);
    println!("📋 Available endpoints:");
    println!("   GET  /state - Get current game state");
    println!("   POST /move - Make a move");
    println!("   POST /reset - Reset the game");
    println!("   GET  /legal_moves?row=X&col=Y - Get legal moves for a piece");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn get_game_state(State(app_state): State<AppState>) -> Json<GameState> {
    let game = app_state.game.lock().unwrap();
    Json(game.get_state())
}

async fn make_move(
    State(app_state): State<AppState>,
    Json(move_req): Json<MoveRequest>,
) -> Json<MoveResponse> {
    let mut game = app_state.game.lock().unwrap();
    let from = (move_req.from[0], move_req.from[1]);
    let to = (move_req.to[0], move_req.to[1]);

    let (success, message) = game.try_move(from, to);

    Json(MoveResponse {
        success,
        message,
        game_state: game.get_state(),
    })
}

async fn reset_game(State(app_state): State<AppState>) -> Json<GameState> {
    let mut game = app_state.game.lock().unwrap();
    *game = CheckersGame::new();
    Json(game.get_state())
}

#[derive(Deserialize)]
struct LegalMovesQuery {
    row: usize,
    col: usize,
}

async fn get_legal_moves(
    State(app_state): State<AppState>,
    Query(query): Query<LegalMovesQuery>,
) -> Json<Vec<[usize; 2]>> {
    let game = app_state.game.lock().unwrap();
    let moves = game.get_legal_moves_from_position((query.row, query.col));
    let moves_array: Vec<[usize; 2]> = moves.into_iter().map(|(r, c)| [r, c]).collect();
    Json(moves_array)
}
