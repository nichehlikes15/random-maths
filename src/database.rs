use sqlx::{Sqlite, SqlitePool, migrate::MigrateDatabase};

pub async fn pool(db_url: &str) -> Result<SqlitePool, sqlx::Error> {
    if !Sqlite::database_exists(db_url).await.unwrap_or(false) {
        //check for database file
        Sqlite::create_database(db_url).await?; //create database file
    }

    let pool = SqlitePool::connect(db_url).await?; //connection to database

    Ok(pool)
}

pub async fn insert(user: String, duration: f32, pool: SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO random_maths (user, duration) VALUES ($1, $2)")
        .bind(user)
        .bind(duration)
        .execute(&pool)
        .await?;
    Ok(())
}
