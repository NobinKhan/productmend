//! SINGLE SOURCE OF TRUTH for ProductMend domain models and DTOs.
//! Backend structs live here and nowhere else; the frontend mirrors these
//! 1-to-1 in `frontend/src/types/api.ts`.

pub mod audit;
pub mod tenant;
