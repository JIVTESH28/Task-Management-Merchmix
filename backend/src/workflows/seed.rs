//! Creates the two users the assessment asks for.

use anyhow::anyhow;

use crate::{
    error::{AppError, AppResult},
    models::user::{Role, SeedUser, UsersResponse},
    repositories::users,
    state::AppState,
};

/// Creates or refreshes Admin and James Bond in the General team, with passwords from the environment.
pub async fn seed_users(state: &AppState) -> AppResult<UsersResponse> {
    let config = &state.config;
    let (admin_hash, bond_hash) = tokio::try_join!(
        hash_seed_password(state, "SEED_ADMIN_PASSWORD", &config.seed_admin_password),
        hash_seed_password(state, "SEED_BOND_PASSWORD", &config.seed_bond_password),
    )?;
    let admin = SeedUser {
        full_name: "Admin",
        email: "admin@example.com",
        hashed_password: admin_hash,
        role: Role::Admin,
    };
    let bond = SeedUser {
        full_name: "James Bond",
        email: "jamesbond@example.com",
        hashed_password: bond_hash,
        role: Role::Staff,
    };

    let mut transaction = state.db.begin().await?;
    let seeded = vec![
        users::upsert(&mut *transaction, &admin).await?,
        users::upsert(&mut *transaction, &bond).await?,
    ];
    let user_ids: Vec<_> = seeded.iter().map(|user| user.id).collect();
    users::join_general_team(&mut *transaction, &user_ids).await?;
    transaction.commit().await?;
    Ok(UsersResponse { users: seeded })
}

/// Hashes a seed password, or fails naming the variable that is not set.
async fn hash_seed_password(
    state: &AppState,
    variable: &str,
    password: &Option<String>,
) -> AppResult<String> {
    let password = password
        .clone()
        .ok_or_else(|| AppError::Internal(anyhow!("{variable} is not set")))?;
    state.passwords.hash(password).await
}
