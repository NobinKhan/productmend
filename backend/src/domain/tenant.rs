//! Multi-tenant domain models: users, workspaces, roles, permissions, and
//! the per-request `TenantContext`.
//!
//! These types are exercised by the Day-2 auth/RBAC and workspace routes
//! (docs/BUILD_PLAN.md); the Day-1 anonymous pipeline does not use them yet.

#![allow(dead_code)]

use serde::{Deserialize, Serialize};

/// Workspace roles (ARCHITECTURE.md §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Admin,
    Member,
    Viewer,
}

/// Declarative RBAC permissions enforced centrally in `auth/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Permission {
    AuditRead,
    AuditCreate,
    AuditShare,
    AuditDelete,
    MemberInvite,
    MemberRoleUpdate,
    WorkspaceManage,
}

/// Resolved once per authenticated request by the `TenantContext` extractor.
/// Handlers and repositories MUST use this — `workspace_id` is never accepted
/// from client payloads.
#[derive(Debug, Clone)]
pub struct TenantContext {
    pub user_id: String,
    pub workspace_id: String,
    pub role: Role,
}

/// Public user projection (no password hash, no OAuth subject).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserDto {
    pub id: String,
    pub email: String,
    pub full_name: String,
}

/// Workspace projection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceDto {
    pub id: String,
    pub name: String,
    pub slug: String,
    /// One of `free | starter | growth | agency`.
    pub plan: String,
    pub monthly_audit_limit: i64,
    pub created_at: String,
}

/// Workspace member row with the assigned role.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberDto {
    pub user_id: String,
    pub email: String,
    pub full_name: String,
    pub role: Role,
    pub created_at: String,
}
