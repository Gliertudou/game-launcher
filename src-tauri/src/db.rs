use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct Game {
    pub id: i32,
    pub name: String,
    pub exe_path: String,
    pub cover_path: Option<String>,
    pub category: Option<String>,
}

pub struct DbState {
    pub conn: Connection,
}

pub fn init_db(app_data_dir: &Path) -> Result<DbState, String> {
    std::fs::create_dir_all(app_data_dir).map_err(|e| format!("Failed to create app data dir: {}", e))?;

    let db_path = app_data_dir.join("launcher.db");
    let conn = Connection::open(&db_path).map_err(|e| format!("Failed to open database: {}", e))?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS games (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            exe_path TEXT NOT NULL UNIQUE,
            cover_path TEXT,
            category TEXT
        )",
        [],
    )
    .map_err(|e| format!("Failed to create table: {}", e))?;

    Ok(DbState { conn })
}

pub fn db_add_game(conn: &Connection, name: &str, exe_path: &str) -> Result<String, String> {
    conn.execute(
        "INSERT INTO games (name, exe_path) VALUES (?1, ?2)",
        rusqlite::params![name, exe_path],
    )
    .map_err(|e| format!("Failed to add game: {}", e))?;

    Ok("Game added successfully".to_string())
}

pub fn db_get_games(conn: &Connection) -> Result<Vec<Game>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, exe_path, cover_path, category FROM games")
        .map_err(|e| format!("Failed to prepare query: {}", e))?;

    let game_iter = stmt
        .query_map([], |row| {
            Ok(Game {
                id: row.get(0)?,
                name: row.get(1)?,
                exe_path: row.get(2)?,
                cover_path: row.get(3)?,
                category: row.get(4)?,
            })
        })
        .map_err(|e| format!("Failed to query games: {}", e))?;

    let mut games = Vec::new();
    for game in game_iter {
        games.push(game.map_err(|e| format!("Failed to read game row: {}", e))?);
    }

    Ok(games)
}

pub fn db_delete_game(conn: &Connection, id: i32) -> Result<String, String> {
    let affected = conn
        .execute("DELETE FROM games WHERE id = ?1", rusqlite::params![id])
        .map_err(|e| format!("Failed to delete game: {}", e))?;

    if affected == 0 {
        return Err(format!("Game with id {} not found", id));
    }

    Ok("Game deleted successfully".to_string())
}

pub fn db_update_game(conn: &Connection, id: i32, name: &str, exe_path: &str) -> Result<String, String> {
    let affected = conn
        .execute(
            "UPDATE games SET name = ?1, exe_path = ?2 WHERE id = ?3",
            rusqlite::params![name, exe_path, id],
        )
        .map_err(|e| format!("Failed to update game: {}", e))?;

    if affected == 0 {
        return Err(format!("Game with id {} not found", id));
    }

    Ok("Game updated successfully".to_string())
}
