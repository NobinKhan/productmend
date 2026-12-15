//! Turso-Rust (`turso` crate) connection management and migrations.
//!
//! The `turso` crate (0.8.4) is the Rust-native database library — NOT the
//! legacy `libsql` crate. `Builder::new_local(path).build().await` opens a
//! local file (or `:memory:`); with the `sync` feature,
//! `turso::sync::Builder::new_remote(path).with_remote_url(...)` opens a
//! Turso cloud-synced database. All repos live in `db/repos/`; route
//! handlers never write raw SQL.

pub mod repos;

use std::sync::Arc;

use crate::{config::Config, error::AppError};
use tokio::sync::Mutex;
use turso::{Connection, Value};

/// Shared database handle. A single connection guarded by a tokio mutex —
/// sufficient for the Buildathon's single-node deployment profile.
#[derive(Clone)]
pub struct Db {
    conn: Arc<Mutex<Connection>>,
}

/// A scalar bind parameter, converted to a `turso::Value`.
#[derive(Debug, Clone)]
pub enum Param {
    Text(String),
    Int(i64),
    Null,
}

impl From<&str> for Param {
    fn from(value: &str) -> Self {
        Param::Text(value.to_string())
    }
}

impl From<String> for Param {
    fn from(value: String) -> Self {
        Param::Text(value)
    }
}

impl From<i64> for Param {
    fn from(value: i64) -> Self {
        Param::Int(value)
    }
}

impl From<u8> for Param {
    fn from(value: u8) -> Self {
        Param::Int(i64::from(value))
    }
}

impl From<Param> for Value {
    fn from(param: Param) -> Self {
        match param {
            Param::Text(text) => Value::Text(text),
            Param::Int(int) => Value::Integer(int),
            Param::Null => Value::Null,
        }
    }
}

/// A row of decoded column values (positional).
#[derive(Debug, Clone)]
pub struct Row {
    pub cols: Vec<Value>,
}

impl Row {
    /// Decoded `TEXT` column (empty string when NULL).
    pub fn text(&self, index: usize) -> String {
        self.cols
            .get(index)
            .and_then(|v| v.as_text().map(|s| s.to_string()))
            .unwrap_or_default()
    }

    /// Decoded `INTEGER` column (0 when NULL).
    pub fn int(&self, index: usize) -> i64 {
        self.cols
            .get(index)
            .and_then(|v| v.as_integer())
            .copied()
            .unwrap_or(0)
    }
}

impl Db {
    /// Opens the database (local file or Turso cloud sync) and runs all
    /// migrations.
    pub async fn connect_and_migrate(cfg: &Config) -> Result<Self, AppError> {
        let conn = if let (Some(remote_url), Some(auth_token)) = (
            cfg.turso_remote_url.as_deref(),
            cfg.turso_auth_token.as_deref(),
        ) {
            tracing::info!(remote_url, "opening Turso cloud-synced database");
            turso::sync::Builder::new_remote(&cfg.database_path)
                .with_remote_url(remote_url)
                .with_auth_token(auth_token)
                .build()
                .await
                .map_err(|e| AppError::Internal(format!("Turso remote open failed: {e}")))?
                .connect()
                .await
                .map_err(|e| AppError::Internal(format!("Turso connect failed: {e}")))?
        } else {
            tracing::info!(path = %cfg.database_path, "opening local Turso database");
            turso::Builder::new_local(&cfg.database_path)
                .build()
                .await
                .map_err(|e| AppError::Internal(format!("Turso open failed: {e}")))?
                .connect()
                .map_err(|e| AppError::Internal(format!("Turso connect failed: {e}")))?
        };

        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.migrate().await?;
        Ok(db)
    }

    /// Applies `migrations.sql` statement-by-statement (idempotent
    /// `CREATE ... IF NOT EXISTS` schema).
    async fn migrate(&self) -> Result<(), AppError> {
        let sql = include_str!("migrations.sql");
        for statement in sql.split(';') {
            let statement = statement.trim();
            if statement.is_empty() {
                continue;
            }
            // PRAGMA statements must run on every (re)connect; DDL is idempotent.
            self.execute(statement, vec![]).await?;
        }
        tracing::info!("database migrations applied");
        Ok(())
    }

    /// Runs a statement with bound parameters, returning rows affected.
    pub async fn execute(&self, sql: &str, params: Vec<Param>) -> Result<u64, AppError> {
        let conn = self.conn.lock().await;
        let rows = conn
            .execute(sql, to_values(params))
            .await
            .map_err(|e| AppError::Internal(format!("db execute failed: {e}")))?;
        Ok(rows)
    }

    /// Runs a query with bound parameters, returning all decoded rows.
    pub async fn query(&self, sql: &str, params: Vec<Param>) -> Result<Vec<Row>, AppError> {
        let conn = self.conn.lock().await;
        let mut rows = conn
            .query(sql, to_values(params))
            .await
            .map_err(|e| AppError::Internal(format!("db query failed: {e}")))?;

        let mut out = Vec::new();
        while let Some(row) = rows
            .next()
            .await
            .map_err(|e| AppError::Internal(format!("db row fetch failed: {e}")))?
        {
            let mut cols = Vec::new();
            for index in 0.. {
                match row.get_value(index) {
                    Ok(value) => cols.push(value),
                    Err(_) => break, // column index out of range: row fully read
                }
            }
            out.push(Row { cols });
        }
        Ok(out)
    }
}

fn to_values(params: Vec<Param>) -> Vec<Value> {
    params.into_iter().map(Value::from).collect()
}
