use sqlx::{sqlite::SqlitePoolOptions, Pool, Sqlite};
use std::str::FromStr;

#[derive(Clone)]
pub struct Db {
    pool: Pool<Sqlite>,
}

impl Db {
    pub async fn connect(database_url: &str) -> anyhow::Result<Self> {
        let opts = sqlx::sqlite::SqliteConnectOptions::from_str(database_url)?
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(opts)
            .await?;
        let db = Self { pool };
        db.migrate().await?;
        Ok(db)
    }

    async fn migrate(&self) -> anyhow::Result<()> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS whitelist_users (
                user_id TEXT PRIMARY KEY,
                added_by TEXT NOT NULL,
                added_at INTEGER NOT NULL
            );",
        )
        .execute(&self.pool)
        .await?;
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS whitelist_roles (
                role_id TEXT PRIMARY KEY,
                guild_id TEXT NOT NULL,
                added_by TEXT NOT NULL,
                added_at INTEGER NOT NULL
            );",
        )
        .execute(&self.pool)
        .await?;
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS audit_events (
                id TEXT PRIMARY KEY,
                ts INTEGER NOT NULL,
                guild_id TEXT,
                actor_id TEXT NOT NULL,
                action TEXT NOT NULL,
                risk TEXT NOT NULL,
                target_type TEXT,
                target_id TEXT,
                ok INTEGER NOT NULL,
                summary TEXT NOT NULL,
                evidence_json TEXT,
                error_code TEXT
            );",
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub fn pool(&self) -> &Pool<Sqlite> {
        &self.pool
    }

    pub async fn is_user_whitelisted(&self, user_id: u64) -> anyhow::Result<bool> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT user_id FROM whitelist_users WHERE user_id = ?")
                .bind(user_id.to_string())
                .fetch_optional(&self.pool)
                .await?;
        Ok(row.is_some())
    }

    pub async fn list_whitelist_users(&self) -> anyhow::Result<Vec<String>> {
        let rows: Vec<(String,)> =
            sqlx::query_as("SELECT user_id FROM whitelist_users ORDER BY added_at DESC")
                .fetch_all(&self.pool)
                .await?;
        Ok(rows.into_iter().map(|r| r.0).collect())
    }

    pub async fn add_whitelist_user(&self, user_id: u64, added_by: u64) -> anyhow::Result<()> {
        let now = chrono::Utc::now().timestamp();
        sqlx::query(
            "INSERT OR REPLACE INTO whitelist_users(user_id, added_by, added_at) VALUES(?,?,?)",
        )
        .bind(user_id.to_string())
        .bind(added_by.to_string())
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn remove_whitelist_user(&self, user_id: u64) -> anyhow::Result<bool> {
        let res = sqlx::query("DELETE FROM whitelist_users WHERE user_id = ?")
            .bind(user_id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn is_role_whitelisted(&self, guild_id: u64, role_id: u64) -> anyhow::Result<bool> {
        let row: Option<(String,)> = sqlx::query_as(
            "SELECT role_id FROM whitelist_roles WHERE guild_id = ? AND role_id = ?",
        )
        .bind(guild_id.to_string())
        .bind(role_id.to_string())
        .fetch_optional(&self.pool)
        .await?;
        Ok(row.is_some())
    }

    pub async fn list_whitelist_roles(&self, guild_id: u64) -> anyhow::Result<Vec<String>> {
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT role_id FROM whitelist_roles WHERE guild_id = ? ORDER BY added_at DESC",
        )
        .bind(guild_id.to_string())
        .fetch_all(&self.pool)
        .await?;
        Ok(rows.into_iter().map(|r| r.0).collect())
    }

    pub async fn add_whitelist_role(
        &self,
        guild_id: u64,
        role_id: u64,
        added_by: u64,
    ) -> anyhow::Result<()> {
        let now = chrono::Utc::now().timestamp();
        sqlx::query(
            "INSERT OR REPLACE INTO whitelist_roles(role_id, guild_id, added_by, added_at) VALUES(?,?,?,?)",
        )
        .bind(role_id.to_string())
        .bind(guild_id.to_string())
        .bind(added_by.to_string())
        .bind(now)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn remove_whitelist_role(&self, guild_id: u64, role_id: u64) -> anyhow::Result<bool> {
        let res = sqlx::query("DELETE FROM whitelist_roles WHERE guild_id = ? AND role_id = ?")
            .bind(guild_id.to_string())
            .bind(role_id.to_string())
            .execute(&self.pool)
            .await?;
        Ok(res.rows_affected() > 0)
    }

    pub async fn log_action(
        &self,
        guild_id: i64,
        channel_id: i64,
        actor_id: i64,
        action: &str,
        mode: &str,
        status: &str,
        summary: &str,
    ) -> anyhow::Result<()> {
        let _ = channel_id;
        let evidence = serde_json::json!({"mode": mode, "status": status}).to_string();
        self.audit(
            Some(guild_id as u64),
            actor_id as u64,
            action,
            "tool",
            Some("channel"),
            None,
            status == "ok",
            summary,
            Some(evidence),
            None,
        )
        .await
    }

    pub async fn audit(
        &self,
        guild_id: Option<u64>,
        actor_id: u64,
        action: &str,
        risk: &str,
        target_type: Option<&str>,
        target_id: Option<String>,
        ok: bool,
        summary: &str,
        evidence_json: Option<String>,
        error_code: Option<&str>,
    ) -> anyhow::Result<()> {
        let id = uuid::Uuid::new_v4().to_string();
        let ts = chrono::Utc::now().timestamp();
        sqlx::query(
            "INSERT INTO audit_events(id,ts,guild_id,actor_id,action,risk,target_type,target_id,ok,summary,evidence_json,error_code)
             VALUES(?,?,?,?,?,?,?,?,?,?,?,?)",
        )
        .bind(id)
        .bind(ts)
        .bind(guild_id.map(|v| v.to_string()))
        .bind(actor_id.to_string())
        .bind(action)
        .bind(risk)
        .bind(target_type)
        .bind(target_id)
        .bind(if ok { 1 } else { 0 })
        .bind(summary)
        .bind(evidence_json)
        .bind(error_code)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
