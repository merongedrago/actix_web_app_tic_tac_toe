use actix_files::NamedFile;
use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;

#[derive(Serialize, Deserialize, Clone)]
struct GameState {
    board: Vec<Vec<String>>,
    current_player: String,
    winner: Option<String>,
    draw: bool,
}

impl GameState {
    fn new() -> Self {
        GameState {
            board: vec![vec!["".to_string(); 3]; 3],
            current_player: "X".to_string(),
            winner: None,
            draw: false,
        }
    }

    fn reset(&mut self) {
        *self = GameState::new();
    }
}

#[get("/")]
async fn index() -> impl Responder {
    NamedFile::open("./static/index.html")
}

#[get("/game")]
async fn get_game_state(data: web::Data<Mutex<GameState>>) -> impl Responder {
    let game_state = data.lock().unwrap();
    HttpResponse::Ok().json(&*game_state)
}

#[post("/game/move")]
async fn make_move(data: web::Data<Mutex<GameState>>, move_info: web::Json<(usize, usize)>) -> impl Responder {
    let mut game_state = data.lock().unwrap();
    let (row, col) = move_info.into_inner();

    if game_state.board[row][col] == "" && game_state.winner.is_none() && !game_state.draw {
        game_state.board[row][col] = game_state.current_player.clone();
        if check_winner(&game_state.board, &game_state.current_player) {
            game_state.winner = Some(game_state.current_player.clone());
        } else if check_full(&game_state.board) {
            game_state.draw = true;
        } else {
            game_state.current_player = if game_state.current_player == "X" { "O".to_string() } else { "X".to_string() };
        }
        HttpResponse::Ok().json(&*game_state)
    } else {
        HttpResponse::BadRequest().body("Invalid move")
    }
}

#[post("/game/reset")]
async fn reset_game(data: web::Data<Mutex<GameState>>) -> impl Responder {
    let mut game_state = data.lock().unwrap();
    game_state.reset();
    HttpResponse::Ok().json(&*game_state)
}

fn check_winner(board: &Vec<Vec<String>>, player: &str) -> bool {
    // Check rows, columns, and diagonals for a win
    for i in 0..3 {
        if board[i][0] == *player && board[i][1] == *player && board[i][2] == *player {
            return true;
        }
        if board[0][i] == *player && board[1][i] == *player && board[2][i] == *player {
            return true;
        }
    }
    if board[0][0] == *player && board[1][1] == *player && board[2][2] == *player {
        return true;
    }
    if board[0][2] == *player && board[1][1] == *player && board[2][0] == *player {
        return true;
    }
    return false;
}

fn check_full(board: &Vec<Vec<String>>) -> bool {
    for row in board {
        for cell in row {
            if cell == "" {
                return false;
            }
        }
    }
    true
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let initial_state = GameState::new();

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(Mutex::new(initial_state.clone())))
            .service(index)
            .service(get_game_state)
            .service(make_move)
            .service(reset_game)
    })
    .bind(("0.0.0.0", 4080))?
    .run()
    .await
}