//! Users and sessions persistence.

use crate::{
    db::{Db, Param},
    domain::tenant::{Role, TenantContext, UserDto},
    error::AppError,
};

pub struct StoredUser {
    pub id: String,
    pub email: String,
    pub full_name: String,
    pub password_hash: Option<String>,
}

pub async fn find_user_by_email(db: &Db, email: &str) -> Result<Option<StoredUser>, AppError> {
    let rows = db
        .query(
            "SELECT id, email, full_name, password_hash FROM users WHERE email = ?1",
            vec![Param::Text(email.trim().to_ascii_lowercase())],
        )
        .await?;
    Ok(rows.into_iter().next().map(|row| StoredUser {
        id: row.text(0),
        email: row.text(1),
        full_name: row.text(2),
        password_hash: if row.text(3).is_empty() {
            None
        } else {
            Some(row.text(3))
        },
    }))
}

pub async fn create_user(
    db: &Db,
    id: &str,
    email: &str,
    password_hash: &str,
    full_name: &str,
) -> Result<(), AppError> {
    db.execute(
        "INSERT INTO users (id, email, password_hash, full_name) VALUES (?1, ?2, ?3, ?4)",
        vec![
            Param::Text(id.to_string()),
            Param::Text(email.trim().to_ascii_lowercase()),
            Param::Text(password_hash.to_string()),
            Param::Text(full_name.trim().to_string()),
        ],
    )
    .await?;
    Ok(())
}

pub async fn create_session(
    db: &Db,
    id: &str,
    user_id: &str,
    workspace_id: &str,
    token_hash: &str,
    days: i64,
) -> Result<(), AppError> {
    db.execute(
        "INSERT INTO sessions (id, user_id, active_workspace_id, token_hash, expires_at) \
         VALUES (?1, ?2, ?3, ?4, strftime('%Y-%m-%dT%H:%M:%fZ', 'now', ?5))",
        vec![
            Param::Text(id.to_string()),
            Param::Text(user_id.to_string()),
            Param::Text(workspace_id.to_string()),
            Param::Text(token_hash.to_string()),
            Param::Text(format!("+{days} days")),
        ],
    )
    .await?;
    Ok(())
}

/// Resolves a live session into the tenant context plus user projection.
pub async fn session_tenant(
    db: &Db,
    token_hash: &str,
) -> Result<Option<(TenantContext, UserDto)>, AppError> {
    let rows = db
        .query(
            "SELECT s.user_id, s.active_workspace_id, m.role, u.email, u.full_name \
             FROM sessions s \
             JOIN users u ON u.id = s.user_id \
             JOIN workspace_members m \
               ON m.workspace_id = s.active_workspace_id AND m.user_id = s.user_id \
             WHERE s.token_hash = ?1 \
               AND s.expires_at > strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            vec![Param::Text(token_hash.to_string())],
        )
        .await?;
    Ok(rows.into_iter().next().and_then(|row| {
        let role = Role::parse(&row.text(2))?;
        Some((
            TenantContext {
                user_id: row.text(0),
                workspace_id: row.text(1),
                role,
            },
            UserDto {
                id: row.text(0),
                email: row.text(3),
                full_name: row.text(4),
            },
        ))
    }))
}

pub async fn delete_session(db: &Db, token_hash: &str) -> Result<(), AppError> {
    db.execute(
        "DELETE FROM sessions WHERE token_hash = ?1",
        vec![Param::Text(token_hash.to_string())],
    )
    .await?;
    Ok(())
}

/// Moves the session to another workspace (membership is validated by the
/// caller before this runs).
pub async fn update_session_workspace(
    db: &Db,
    token_hash: &str,
    workspace_id: &str,
) -> Result<u64, AppError> {
    db.execute(
        "UPDATE sessions SET active_workspace_id = ?1 WHERE token_hash = ?2",
        vec![
            Param::Text(workspace_id.to_string()),
            Param::Text(token_hash.to_string()),
        ],
    )
    .await
}
