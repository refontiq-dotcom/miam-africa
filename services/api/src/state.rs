use sqlx::PgPool;

#[derive(Clone, Default)]
pub struct AppState {
    pub database: Option<PgPool>,
}
