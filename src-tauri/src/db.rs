use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct Game {
    pub id: i64,
    pub name: String,
    pub exe_path: String,
    pub cover_path: Option<String>,
    pub category: Option<String>,
    pub play_count: i64,
    pub last_played: Option<String>,
}

pub struct DbState {
    pub conn: Connection,
}

pub fn db_init(app_data_dir: &Path) -> Result<DbState, String> {
    std::fs::create_dir_all(app_data_dir)
        .map_err(|e| format!("Failed to create app data dir: {}", e))?;
    let db_path = app_data_dir.join("games.db");
    let conn = Connection::open(&db_path)
        .map_err(|e| format!("Failed to open database at {:?}: {}", db_path, e))?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS games (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            exe_path TEXT NOT NULL,
            cover_path TEXT,
            category TEXT,
            play_count INTEGER DEFAULT 0,
            last_played TEXT
        );"
    ).map_err(|e| format!("Failed to create table: {}", e))?;
    migrate(&conn)?;
    Ok(DbState { conn })
}

fn migrate(conn: &Connection) -> Result<(), String> {
    let has_play_count: bool = conn
        .prepare("SELECT play_count FROM games LIMIT 0")
        .map(|_| true)
        .unwrap_or(false);
    if !has_play_count {
        conn.execute_batch(
            "ALTER TABLE games ADD COLUMN play_count INTEGER DEFAULT 0;
             ALTER TABLE games ADD COLUMN last_played TEXT;"
        ).map_err(|e| format!("Migration failed: {}", e))?;
    }

    let has_cover_path: bool = conn
        .prepare("SELECT cover_path FROM games LIMIT 0")
        .map(|_| true)
        .unwrap_or(false);
    if !has_cover_path {
        conn.execute_batch("ALTER TABLE games ADD COLUMN cover_path TEXT")
            .map_err(|e| format!("Migration (cover_path) failed: {}", e))?;
    }

    Ok(())
}

pub fn db_add_game(
    conn: &Connection,
    name: &str,
    exe_path: &str,
    cover_path: Option<&str>,
) -> Result<String, String> {
    conn.execute(
        "INSERT INTO games (name, exe_path, cover_path) VALUES (?1, ?2, ?3)",
        params![name, exe_path, cover_path],
    )
    .map_err(|e| format!("Failed to add game: {}", e))?;
    Ok("Game added successfully".to_string())
}

pub fn db_get_games(conn: &Connection) -> Result<Vec<Game>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, exe_path, cover_path, category, play_count, last_played FROM games ORDER BY play_count DESC, name ASC")
        .map_err(|e| format!("Failed to prepare statement: {}", e))?;
    let games: Vec<Game> = stmt
        .query_map([], |row| {
            Ok(Game {
                id: row.get(0)?,
                name: row.get(1)?,
                exe_path: row.get(2)?,
                cover_path: row.get(3)?,
                category: row.get(4)?,
                play_count: row.get(5)?,
                last_played: row.get(6)?,
            })
        })
        .map_err(|e| format!("Failed to query games: {}", e))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Failed to deserialize game: {}", e))?;
    Ok(games)
}

pub fn db_delete_game(conn: &Connection, id: i64) -> Result<String, String> {
    conn.execute("DELETE FROM games WHERE id = ?1", params![id])
        .map_err(|e| format!("Failed to delete game: {}", e))?;
    Ok("Game deleted successfully".to_string())
}

pub fn db_update_game(
    conn: &Connection,
    id: i64,
    name: &str,
    exe_path: &str,
    cover_path: Option<&str>,
    category: Option<&str>,
) -> Result<String, String> {
    conn.execute(
        "UPDATE games SET name = ?1, exe_path = ?2, cover_path = ?3, category = ?4 WHERE id = ?5",
        params![name, exe_path, cover_path, category, id],
    )
    .map_err(|e| format!("Failed to update game: {}", e))?;
    Ok("Game updated successfully".to_string())
}

pub fn db_record_launch(conn: &Connection, id: i64) -> Result<String, String> {
    let now = chrono::Local::now().to_rfc3339();
    conn.execute(
        "UPDATE games SET play_count = play_count + 1, last_played = ?1 WHERE id = ?2",
        params![now, id],
    )
    .map_err(|e| format!("Failed to record launch: {}", e))?;
    Ok("Launch recorded".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_memory_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS games (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                exe_path TEXT NOT NULL,
                cover_path TEXT,
                category TEXT,
                play_count INTEGER DEFAULT 0,
                last_played TEXT
            );"
        ).unwrap();
        conn
    }

    #[test]
    fn test_add_and_get_games() {
        let conn = in_memory_db();
        db_add_game(&conn, "Test Game", "C:\\test.exe", None).unwrap();
        db_add_game(&conn, "Game 2", "C:\\game2.exe", Some("C:\\icon.png")).unwrap();
        let games = db_get_games(&conn).unwrap();
        assert_eq!(games.len(), 2);
        assert_eq!(games[0].name, "Test Game");
        assert_eq!(games[1].cover_path, Some("C:\\icon.png".to_string()));
    }

    #[test]
    fn test_delete_game() {
        let conn = in_memory_db();
        db_add_game(&conn, "To Delete", "C:\\del.exe", None).unwrap();
        let games = db_get_games(&conn).unwrap();
        assert_eq!(games.len(), 1);
        db_delete_game(&conn, games[0].id).unwrap();
        let games = db_get_games(&conn).unwrap();
        assert_eq!(games.len(), 0);
    }

    #[test]
    fn test_update_game() {
        let conn = in_memory_db();
        db_add_game(&conn, "Old Name", "C:\\old.exe", None).unwrap();
        let games = db_get_games(&conn).unwrap();
        let id = games[0].id;
        db_update_game(&conn, id, "New Name", "C:\\new.exe", Some("C:\\icon.png"), Some("RPG")).unwrap();
        let games = db_get_games(&conn).unwrap();
        assert_eq!(games[0].name, "New Name");
        assert_eq!(games[0].exe_path, "C:\\new.exe");
        assert_eq!(games[0].cover_path, Some("C:\\icon.png".to_string()));
        assert_eq!(games[0].category, Some("RPG".to_string()));
    }

    #[test]
    fn test_record_launch() {
        let conn = in_memory_db();
        db_add_game(&conn, "Launch Test", "C:\\launch.exe", None).unwrap();
        let games = db_get_games(&conn).unwrap();
        let id = games[0].id;
        assert_eq!(games[0].play_count, 0);
        assert!(games[0].last_played.is_none());
        db_record_launch(&conn, id).unwrap();
        let games = db_get_games(&conn).unwrap();
        assert_eq!(games[0].play_count, 1);
        assert!(games[0].last_played.is_some());
        db_record_launch(&conn, id).unwrap();
        let games = db_get_games(&conn).unwrap();
        assert_eq!(games[0].play_count, 2);
    }

    #[test]
    fn test_get_games_sorted_by_play_count() {
        let conn = in_memory_db();
        db_add_game(&conn, "Popular", "C:\\pop.exe", None).unwrap();
        db_add_game(&conn, "Unpopular", "C:\\unpop.exe", None).unwrap();
        let games = db_get_games(&conn).unwrap();
        db_record_launch(&conn, games[1].id).unwrap();
        db_record_launch(&conn, games[1].id).unwrap();
        let games = db_get_games(&conn).unwrap();
        assert_eq!(games[0].name, "Popular");
        assert_eq!(games[0].play_count, 2);
    }

    #[test]
    fn test_delete_nonexistent_game() {
        let conn = in_memory_db();
        let result = db_delete_game(&conn, 999);
        assert!(result.is_ok());
    }

    #[test]
    fn test_migration_adds_missing_columns() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE games (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                exe_path TEXT NOT NULL,
                category TEXT
            );"
        ).unwrap();
        conn.execute("INSERT INTO games (name, exe_path) VALUES ('Old', 'C:\\old.exe')", []).unwrap();
        migrate(&conn).unwrap();
        let games = db_get_games(&conn).unwrap();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].play_count, 0);
        assert!(games[0].last_played.is_none());
        assert!(games[0].cover_path.is_none());
    }
}
