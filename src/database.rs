use sqlx::{sqlite::SqliteQueryResult, Sqlite, SqlitePool, migrate::MigrateDatabase};

pub async fn database_check(db_url: &str) -> Result<SqlitePool, sqlx::Error> {
    if !Sqlite::database_exists(db_url).await.unwrap_or(false) { //check for database file
        Sqlite::create_database(db_url).await?; //create database file
    }

    let pool = SqlitePool::connect(db_url).await?; //connection to database

    sqlx::query("PRAGMA foreign_keys = ON;")
        .execute(&pool)
        .await?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS random_maths (
            user TEXT NOT NULL,
            time INTEGER NOT NULL
        );"
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

#[async_std::main]
async fn main(){
    let db_url = "sqlite://sqlite.db";

    match database_check(db_url).await {
        Ok(_pool) => println!("Database and table are ready!"),
        Err(e) => eprintln!("Failed to set up database: {}", e),
    }
}
