use sqlx::{SqlitePool, Row};
use crate::models::{User};
use argon2::{Argon2, password_hash::{PasswordHash, PasswordVerifier, SaltString}, PasswordHasher};
use rand::rngs::OsRng;

pub async fn init_db(pool: &SqlitePool) -> sqlx::Result<()> {
    sqlx::query(r#"
        CREATE TABLE IF NOT EXISTS users (
            username TEXT PRIMARY KEY,
            password_hash TEXT NOT NULL,
            role TEXT NOT NULL,
            disabled INTEGER NOT NULL DEFAULT 0
        );
    "#).execute(pool).await?;

    // default admin if missing
    let exists: (i64,) = sqlx::query_as("SELECT COUNT(*) as c FROM users WHERE lower(username)=lower('admin')")
        .fetch_one(pool).await?;
    if exists.0 == 0 {
        let hash = hash_password("admin").unwrap_or_else(|_| "invalid".to_string());
        sqlx::query("INSERT INTO users (username, password_hash, role, disabled) VALUES (?1, ?2, 'admin', 0)")
            .bind("admin")
            .bind(hash)
            .execute(pool).await?;
    }
    Ok(())
}

pub fn hash_password(pw: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2.hash_password(pw.as_bytes(), &salt).map_err(|e| anyhow::anyhow!(format!("argon2: {:?}", e)))?.to_string();
    Ok(hash)
}

pub fn verify_password(pw: &str, hashed: &str) -> bool {
    if let Ok(parsed) = PasswordHash::new(hashed) {
        Argon2::default().verify_password(pw.as_bytes(), &parsed).is_ok()
    } else {
        false
    }
}

pub async fn get_user(pool: &SqlitePool, username: &str) -> sqlx::Result<Option<User>> {
    let row = sqlx::query("SELECT username, password_hash, role, disabled FROM users WHERE lower(username)=lower(?1)")
        .bind(username)
        .fetch_optional(pool).await?;
    Ok(row.map(|r| User{
        username: r.get(0),
        password_hash: r.get(1),
        role: r.get(2),
        disabled: r.get(3),
    }))
}


pub async fn list_users(pool: &SqlitePool) -> sqlx::Result<Vec<User>> {
    let rows = sqlx::query("SELECT username, password_hash, role, disabled FROM users ORDER BY username")
        .fetch_all(pool).await?;
    Ok(rows.into_iter().map(|r| User{
        username: r.get(0),
        password_hash: r.get(1),
        role: r.get(2),
        disabled: r.get(3),
    }).collect())
}

pub async fn upsert_user(pool: &SqlitePool, username: &str, password: Option<&str>, role: &str) -> sqlx::Result<()> {
    if let Some(pw) = password {
        let hash = super::db::hash_password(pw).unwrap();
        sqlx::query(r#"
            INSERT INTO users (username, password_hash, role, disabled)
            VALUES (?1, ?2, ?3, 0)
            ON CONFLICT(username) DO UPDATE SET password_hash=excluded.password_hash, role=excluded.role
        "#)
        .bind(username)
        .bind(hash)
        .bind(role)
        .execute(pool).await?;
    } else {
        sqlx::query(r#"
            UPDATE users SET role=?2 WHERE username=?1
        "#).bind(username).bind(role).execute(pool).await?;
    }
    Ok(())
}

pub async fn delete_user(pool: &SqlitePool, username: &str) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM users WHERE lower(username)=lower(?1)")
        .bind(username)
        .execute(pool).await?;
    Ok(())
}
