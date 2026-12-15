//! The `TenantContext` extractor — resolves the session cookie once per
//! request into `{ user_id, workspace_id, role }`. Every authenticated route
//! takes this type; `workspace_id` is never read from client payloads.

use axum::{extract::FromRequestParts, http::request::Parts};
use axum_extra::extract::cookie::CookieJar;

use crate::{
    auth::{hash_token, SESSION_COOKIE},
    db::repos::auth_repo,
    domain::tenant::{TenantContext, UserDto},
    error::AppError,
    routes::SharedState,
};

/// Resolved session details: tenant context plus the public user projection.
pub struct SessionDetails {
    pub tenant: TenantContext,
    pub user: UserDto,
}

impl FromRequestParts<SharedState> for TenantContext {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &SharedState,
    ) -> Result<Self, Self::Rejection> {
        Ok(session_from_parts(parts, state).await?.tenant)
    }
}

impl FromRequestParts<SharedState> for SessionDetails {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &SharedState,
    ) -> Result<Self, Self::Rejection> {
        session_from_parts(parts, state).await
    }
}

async fn session_from_parts(
    parts: &mut Parts,
    state: &SharedState,
) -> Result<SessionDetails, AppError> {
    let jar = CookieJar::from_headers(&parts.headers);
    let token = jar
        .get(SESSION_COOKIE)
        .map(|cookie| cookie.value().to_string())
        .ok_or_else(|| AppError::Unauthorized("Please sign in to continue.".to_string()))?;

    let token_hash = hash_token(&token);
    auth_repo::session_tenant(&state.db, &token_hash)
        .await?
        .map(|(tenant, user)| SessionDetails { tenant, user })
        .ok_or_else(|| {
            AppError::Unauthorized("Your session has expired. Please sign in again.".to_string())
        })
}
