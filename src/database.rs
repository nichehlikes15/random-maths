use sqlx::{Sqlite, SqlitePool, migrate::MigrateDatabase, Row};

pub async fn pool(db_url: &str) -> Result<SqlitePool, sqlx::Error> {
    if !Sqlite::database_exists(db_url).await.unwrap_or(false) {
        //check for database file
        Sqlite::create_database(db_url).await?; //create database file
    }

    let pool = SqlitePool::connect(db_url).await?; //connection to database

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS random_maths (id INTEGER PRIMARY KEY AUTOINCREMENT, user TEXT NOT NULL UNIQUE, password TEXT NOT NULL, duration REAL)"
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

pub async fn insert(user: String, password: String, duration: f32, pool: SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO random_maths (user, password, duration) VALUES ($1, $2, $3)")
        .bind(user)
        .bind(password)
        .bind(duration)
        .execute(&pool)
        .await?;
    Ok(())
}

pub async fn check(user: String, password: String, pool: &SqlitePool,) -> Result<bool, sqlx::Error> {
    let data = sqlx::query("SELECT username, password, duration FROM SqlTable WHERE username = ? AND password = ?")
    .bind(&user)
    .bind(&password)
    .fetch_optional(pool)
    .await?;

    match data {
        Some(row) => {
            let stored_password: String = row.get("Password");
            Ok(stored_password == password)
        }
        None => Ok(false)
    }
}

pub async fn update(user: String, password: String, duration: f32, pool: &SqlitePool) -> Result<(), sqlx::Error> {
    if check(user.clone(), password.clone(), pool).await? {
        println!("Checks out");

        let result = sqlx::query("UPDATE random_maths SET duration = ? WHERE username = ? AND password = ?")
        .bind(duration)
        .bind(&user)
        .bind(&password)
        .execute(pool)
        .await?;

        if result.rows_affected() == 0 {
            println!("No rows updated");
        }
    }
    Ok(())
}
