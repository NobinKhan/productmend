//! Authentication routes: register, login, logout, and `me`.

use axum::{extract::State, Json};
use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use serde::Deserialize;

use crate::{
    auth::{
        self, hash_password, hash_token, middleware::SessionDetails, random_token, verify_password,
        SESSION_COOKIE, SESSION_DAYS,
    },
    db::repos::{auth_repo, workspace_repo},
    domain::tenant::{AuthMeResponse, Role, UserDto},
    error::AppError,
    routes::SharedState,
};

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub full_name: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// `POST /api/v1/auth/register` — creates the user plus their personal
/// workspace (owner role) and signs them in.
pub async fn register(
    State(state): State<SharedState>,
    jar: CookieJar,
    Json(request): Json<RegisterRequest>,
) -> Result<(CookieJar, Json<AuthMeResponse>), AppError> {
    auth::validate_email(&request.email)?;
    auth::validate_password(&request.password)?;
    if request.full_name.trim().is_empty() {
        return Err(AppError::Validation(
            "Please provide your name.".to_string(),
        ));
    }
    if auth_repo::find_user_by_email(&state.db, &request.email)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(
            "An account with this email already exists. Please sign in.".to_string(),
        ));
    }

    let user_id = ulid::Ulid::new().to_string();
    let password_hash = hash_password(request.password.clone()).await?;
    auth_repo::create_user(
        &state.db,
        &user_id,
        &request.email,
        &password_hash,
        &request.full_name,
    )
    .await?;

    // Personal workspace with the owner role.
    let workspace_id = ulid::Ulid::new().to_string();
    let first_name = request.full_name.split_whitespace().next().unwrap_or("My");
    let workspace_name = format!("{first_name}'s Workspace");
    let slug = format!(
        "{}-{}",
        slugify(&workspace_name),
        workspace_id[..8].to_ascii_lowercase()
    );
    workspace_repo::create_workspace(&state.db, &workspace_id, &workspace_name, &slug, "free", 10)
        .await?;
    workspace_repo::add_member(&state.db, &workspace_id, &user_id, Role::Owner).await?;

    let jar = start_session(&state, jar, &user_id, &workspace_id).await?;
    let user = UserDto {
        id: user_id,
        email: request.email.trim().to_ascii_lowercase(),
        full_name: request.full_name.trim().to_string(),
    };
    let response = me_payload(&state, user, &workspace_id, Role::Owner).await?;
    Ok((jar, Json(response)))
}

/// `POST /api/v1/auth/login`
pub async fn login(
    State(state): State<SharedState>,
    jar: CookieJar,
    Json(request): Json<LoginRequest>,
) -> Result<(CookieJar, Json<AuthMeResponse>), AppError> {
    let Some(user) = auth_repo::find_user_by_email(&state.db, &request.email).await? else {
        return Err(AppError::Unauthorized(
            "Incorrect email or password.".to_string(),
        ));
    };
    let Some(stored_hash) = user.password_hash.clone() else {
        return Err(AppError::Unauthorized(
            "This account uses a different sign-in method.".to_string(),
        ));
    };
    if !verify_password(request.password, stored_hash).await? {
        return Err(AppError::Unauthorized(
            "Incorrect email or password.".to_string(),
        ));
    }

    let Some(workspace_id) = workspace_repo::first_workspace_for_user(&state.db, &user.id).await?
    else {
        return Err(AppError::Forbidden(
            "Your account has no workspace yet. Please contact support.".to_string(),
        ));
    };
    let role = workspace_repo::membership_role(&state.db, &workspace_id, &user.id)
        .await?
        .ok_or_else(|| AppError::Forbidden("Workspace membership missing.".to_string()))?;

    let jar = start_session(&state, jar, &user.id, &workspace_id).await?;
    let user_dto = UserDto {
        id: user.id,
        email: user.email,
        full_name: user.full_name,
    };
    let response = me_payload(&state, user_dto, &workspace_id, role).await?;
    Ok((jar, Json(response)))
}

/// `POST /api/v1/auth/logout` — deletes the session and clears the cookie.
pub async fn logout(
    State(state): State<SharedState>,
    jar: CookieJar,
) -> Result<CookieJar, AppError> {
    if let Some(cookie) = jar.get(SESSION_COOKIE) {
        let token_hash = hash_token(cookie.value());
        auth_repo::delete_session(&state.db, &token_hash).await?;
    }
    Ok(jar.remove(Cookie::from(SESSION_COOKIE)))
}

/// `GET /api/v1/auth/me`
pub async fn me(
    State(state): State<SharedState>,
    session: SessionDetails,
) -> Result<Json<AuthMeResponse>, AppError> {
    let workspaces = workspace_repo::list_for_user(&state.db, &session.tenant.user_id).await?;
    Ok(Json(AuthMeResponse {
        user: session.user,
        workspaces,
        active_workspace_id: session.tenant.workspace_id,
        role: session.tenant.role,
    }))
}

/// Creates a session row and returns the cookie jar with the session cookie.
async fn start_session(
    state: &SharedState,
    jar: CookieJar,
    user_id: &str,
    workspace_id: &str,
) -> Result<CookieJar, AppError> {
    let token = random_token()?;
    let token_hash = hash_token(&token);
    let session_id = ulid::Ulid::new().to_string();
    auth_repo::create_session(
        &state.db,
        &session_id,
        user_id,
        workspace_id,
        &token_hash,
        SESSION_DAYS,
    )
    .await?;

    let cookie = Cookie::build((SESSION_COOKIE, token))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .secure(!state.cfg.app_env.is_development())
        .build();
    Ok(jar.add(cookie))
}

async fn me_payload(
    state: &SharedState,
    user: UserDto,
    workspace_id: &str,
    role: Role,
) -> Result<AuthMeResponse, AppError> {
    let workspaces = workspace_repo::list_for_user(&state.db, &user.id).await?;
    Ok(AuthMeResponse {
        user,
        workspaces,
        active_workspace_id: workspace_id.to_string(),
        role,
    })
}

fn slugify(value: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in value.to_ascii_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "workspace".to_string()
    } else {
        slug
    }
}
