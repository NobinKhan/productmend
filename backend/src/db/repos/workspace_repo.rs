//! Workspaces and membership persistence.

use crate::{
    db::{Db, Param},
    domain::tenant::{MemberDto, Role, WorkspaceDto},
    error::AppError,
};

pub async fn create_workspace(
    db: &Db,
    id: &str,
    name: &str,
    slug: &str,
    plan: &str,
    monthly_audit_limit: i64,
) -> Result<(), AppError> {
    db.execute(
        "INSERT INTO workspaces (id, name, slug, plan, monthly_audit_limit) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        vec![
            Param::Text(id.to_string()),
            Param::Text(name.to_string()),
            Param::Text(slug.to_string()),
            Param::Text(plan.to_string()),
            Param::Int(monthly_audit_limit),
        ],
    )
    .await?;
    Ok(())
}

pub async fn add_member(
    db: &Db,
    workspace_id: &str,
    user_id: &str,
    role: Role,
) -> Result<(), AppError> {
    db.execute(
        "INSERT OR REPLACE INTO workspace_members (workspace_id, user_id, role) \
         VALUES (?1, ?2, ?3)",
        vec![
            Param::Text(workspace_id.to_string()),
            Param::Text(user_id.to_string()),
            Param::Text(role.as_str().to_string()),
        ],
    )
    .await?;
    Ok(())
}

pub async fn list_for_user(db: &Db, user_id: &str) -> Result<Vec<WorkspaceDto>, AppError> {
    let rows = db
        .query(
            "SELECT w.id, w.name, w.slug, w.plan, w.monthly_audit_limit, w.created_at \
             FROM workspaces w \
             JOIN workspace_members m ON m.workspace_id = w.id \
             WHERE m.user_id = ?1 \
             ORDER BY w.created_at ASC",
            vec![Param::Text(user_id.to_string())],
        )
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| WorkspaceDto {
            id: row.text(0),
            name: row.text(1),
            slug: row.text(2),
            plan: row.text(3),
            monthly_audit_limit: row.int(4),
            created_at: row.text(5),
        })
        .collect())
}

/// The role of `user_id` in `workspace_id`, if a member.
pub async fn membership_role(
    db: &Db,
    workspace_id: &str,
    user_id: &str,
) -> Result<Option<Role>, AppError> {
    let rows = db
        .query(
            "SELECT role FROM workspace_members WHERE workspace_id = ?1 AND user_id = ?2",
            vec![
                Param::Text(workspace_id.to_string()),
                Param::Text(user_id.to_string()),
            ],
        )
        .await?;
    Ok(rows
        .into_iter()
        .next()
        .and_then(|row| Role::parse(&row.text(0))))
}

/// The user's first workspace (used to seed a new session at login).
pub async fn first_workspace_for_user(db: &Db, user_id: &str) -> Result<Option<String>, AppError> {
    let rows = db
        .query(
            "SELECT workspace_id FROM workspace_members WHERE user_id = ?1 \
             ORDER BY created_at ASC LIMIT 1",
            vec![Param::Text(user_id.to_string())],
        )
        .await?;
    Ok(rows.into_iter().next().map(|row| row.text(0)))
}

pub async fn list_members(db: &Db, workspace_id: &str) -> Result<Vec<MemberDto>, AppError> {
    let rows = db
        .query(
            "SELECT m.user_id, u.email, u.full_name, m.role, m.created_at \
             FROM workspace_members m \
             JOIN users u ON u.id = m.user_id \
             WHERE m.workspace_id = ?1 \
             ORDER BY m.created_at ASC",
            vec![Param::Text(workspace_id.to_string())],
        )
        .await?;
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let role = Role::parse(&row.text(3))?;
            Some(MemberDto {
                user_id: row.text(0),
                email: row.text(1),
                full_name: row.text(2),
                role,
                created_at: row.text(4),
            })
        })
        .collect())
}

pub async fn update_member_role(
    db: &Db,
    workspace_id: &str,
    user_id: &str,
    role: Role,
) -> Result<u64, AppError> {
    db.execute(
        "UPDATE workspace_members SET role = ?1 WHERE workspace_id = ?2 AND user_id = ?3",
        vec![
            Param::Text(role.as_str().to_string()),
            Param::Text(workspace_id.to_string()),
            Param::Text(user_id.to_string()),
        ],
    )
    .await
}

/// The workspace's monthly audit quota.
pub async fn monthly_audit_limit(db: &Db, workspace_id: &str) -> Result<Option<i64>, AppError> {
    let rows = db
        .query(
            "SELECT monthly_audit_limit FROM workspaces WHERE id = ?1",
            vec![Param::Text(workspace_id.to_string())],
        )
        .await?;
    Ok(rows.into_iter().next().map(|row| row.int(0)))
}

/// Monthly audit usage for quota enforcement.
pub async fn count_audits_this_month(db: &Db, workspace_id: &str) -> Result<i64, AppError> {
    let rows = db
        .query(
            "SELECT COUNT(*) FROM audits WHERE workspace_id = ?1 \
             AND created_at >= strftime('%Y-%m-01T00:00:00.000Z', 'now')",
            vec![Param::Text(workspace_id.to_string())],
        )
        .await?;
    Ok(rows.into_iter().next().map(|row| row.int(0)).unwrap_or(0))
}
