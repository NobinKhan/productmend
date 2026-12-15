//! Declarative RBAC matrix (ARCHITECTURE.md §3). Single source of truth —
//! handlers call `require_permission` and never compare roles themselves.

use crate::{
    domain::tenant::{Permission, Role},
    error::AppError,
};

/// True when `role` holds `permission`.
pub fn has_permission(role: Role, permission: Permission) -> bool {
    match permission {
        Permission::AuditRead => matches!(
            role,
            Role::Owner | Role::Admin | Role::Member | Role::Viewer
        ),
        Permission::AuditCreate | Permission::AuditShare => {
            matches!(role, Role::Owner | Role::Admin | Role::Member)
        }
        Permission::AuditDelete | Permission::MemberInvite | Permission::MemberRoleUpdate => {
            matches!(role, Role::Owner | Role::Admin)
        }
        Permission::WorkspaceManage => matches!(role, Role::Owner),
    }
}

/// Enforces `permission` for `role`, returning a 403 otherwise.
pub fn require_permission(role: Role, permission: Permission) -> Result<(), AppError> {
    if has_permission(role, permission) {
        Ok(())
    } else {
        Err(AppError::Forbidden(format!(
            "Your role ({}) does not allow this action.",
            role.as_str()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewer_can_read_but_not_write() {
        assert!(has_permission(Role::Viewer, Permission::AuditRead));
        assert!(!has_permission(Role::Viewer, Permission::AuditCreate));
        assert!(!has_permission(Role::Viewer, Permission::AuditDelete));
        assert!(!has_permission(Role::Viewer, Permission::MemberInvite));
    }

    #[test]
    fn member_can_create_and_share_but_not_delete() {
        assert!(has_permission(Role::Member, Permission::AuditCreate));
        assert!(has_permission(Role::Member, Permission::AuditShare));
        assert!(!has_permission(Role::Member, Permission::AuditDelete));
        assert!(!has_permission(Role::Member, Permission::MemberRoleUpdate));
    }

    #[test]
    fn admin_can_delete_and_invite_but_not_manage_workspace() {
        assert!(has_permission(Role::Admin, Permission::AuditDelete));
        assert!(has_permission(Role::Admin, Permission::MemberInvite));
        assert!(!has_permission(Role::Admin, Permission::WorkspaceManage));
    }

    #[test]
    fn owner_can_do_everything() {
        for permission in [
            Permission::AuditRead,
            Permission::AuditCreate,
            Permission::AuditShare,
            Permission::AuditDelete,
            Permission::MemberInvite,
            Permission::MemberRoleUpdate,
            Permission::WorkspaceManage,
        ] {
            assert!(has_permission(Role::Owner, permission));
        }
    }
}
