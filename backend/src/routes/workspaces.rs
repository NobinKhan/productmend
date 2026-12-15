//! Workspace routes: list, switch active workspace, and RBAC-managed
//! team membership.

use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;

use crate::{
    auth::{self, rbac::require_permission},
    db::repos::{auth_repo, workspace_repo},
    domain::tenant::{MemberDto, Permission, Role, TenantContext, WorkspaceDto},
    error::AppError,
    routes::SharedState,
};

/// `GET /api/v1/workspaces`
pub async fn list(
    State(state): State<SharedState>,
    tenant: TenantContext,
) -> Result<Json<Vec<WorkspaceDto>>, AppError> {
    require_permission(tenant.role, Permission::AuditRead)?;
    Ok(Json(
        workspace_repo::list_for_user(&state.db, &tenant.user_id).await?,
    ))
}

#[derive(Debug, Deserialize)]
pub struct SwitchRequest {
    pub workspace_id: String,
}

/// `POST /api/v1/workspaces/switch` — moves the session to another workspace
/// the user is a member of. Returns the new active workspace id.
pub async fn switch(
    State(state): State<SharedState>,
    tenant: TenantContext,
    jar: CookieJar,
    Json(request): Json<SwitchRequest>,
) -> Result<Json<serde_json::Value>, AppError> {
    if workspace_repo::membership_role(&state.db, &request.workspace_id, &tenant.user_id)
        .await?
        .is_none()
    {
        return Err(AppError::NotFound(
            "Workspace not found or you are not a member.".to_string(),
        ));
    }
    let Some(cookie) = jar.get(crate::auth::SESSION_COOKIE) else {
        return Err(AppError::Unauthorized(
            "Please sign in to continue.".to_string(),
        ));
    };
    let token_hash = auth::hash_token(cookie.value());
    auth_repo::update_session_workspace(&state.db, &token_hash, &request.workspace_id).await?;
    Ok(Json(serde_json::json!({
        "active_workspace_id": request.workspace_id,
    })))
}

/// `GET /api/v1/workspaces/members`
pub async fn members(
    State(state): State<SharedState>,
    tenant: TenantContext,
) -> Result<Json<Vec<MemberDto>>, AppError> {
    require_permission(tenant.role, Permission::AuditRead)?;
    Ok(Json(
        workspace_repo::list_members(&state.db, &tenant.workspace_id).await?,
    ))
}

#[derive(Debug, Deserialize)]
pub struct InviteRequest {
    pub email: String,
    pub role: Role,
}

/// `POST /api/v1/workspaces/members` — adds an existing user to the active
/// workspace with the given role.
pub async fn invite(
    State(state): State<SharedState>,
    _headers: HeaderMap,
    tenant: TenantContext,
    Json(request): Json<InviteRequest>,
) -> Result<Json<MemberDto>, AppError> {
    require_permission(tenant.role, Permission::MemberInvite)?;
    auth::validate_email(&request.email)?;
    if request.role == Role::Owner {
        return Err(AppError::Validation(
            "Use workspace transfer to change ownership — you cannot invite another owner."
                .to_string(),
        ));
    }
    let Some(user) = auth_repo::find_user_by_email(&state.db, &request.email).await? else {
        return Err(AppError::NotFound(
            "No ProductMend account uses that email yet. Ask them to sign up first.".to_string(),
        ));
    };
    if workspace_repo::membership_role(&state.db, &tenant.workspace_id, &user.id)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "That person is already a member of this workspace.".to_string(),
        ));
    }
    workspace_repo::add_member(&state.db, &tenant.workspace_id, &user.id, request.role).await?;

    let members = workspace_repo::list_members(&state.db, &tenant.workspace_id).await?;
    members
        .into_iter()
        .find(|member| member.user_id == user.id)
        .map(Json)
        .ok_or_else(|| AppError::Internal("member row vanished after insert".to_string()))
}

#[derive(Debug, Deserialize)]
pub struct UpdateRoleRequest {
    pub role: Role,
}

/// `PATCH /api/v1/workspaces/members/{user_id}`
pub async fn update_role(
    State(state): State<SharedState>,
    tenant: TenantContext,
    Path(user_id): Path<String>,
    Json(request): Json<UpdateRoleRequest>,
) -> Result<Json<MemberDto>, AppError> {
    require_permission(tenant.role, Permission::MemberRoleUpdate)?;
    if request.role == Role::Owner {
        return Err(AppError::Validation(
            "Ownership changes are not supported yet.".to_string(),
        ));
    }
    let current = workspace_repo::membership_role(&state.db, &tenant.workspace_id, &user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Member not found.".to_string()))?;
    if current == Role::Owner {
        return Err(AppError::Forbidden(
            "The workspace owner's role cannot be changed.".to_string(),
        ));
    }
    workspace_repo::update_member_role(&state.db, &tenant.workspace_id, &user_id, request.role)
        .await?;

    let members = workspace_repo::list_members(&state.db, &tenant.workspace_id).await?;
    members
        .into_iter()
        .find(|member| member.user_id == user_id)
        .map(Json)
        .ok_or_else(|| AppError::Internal("member row vanished after update".to_string()))
}
