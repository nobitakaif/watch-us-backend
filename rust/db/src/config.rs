use std::env;


pub struct Config{
    pub db_url : String
}

impl Default for Config{
    fn default() -> Self {
        let connection_url = env::var("DATABASE_URL").unwrap_or_else(|_| panic!("please provide database connection string"));
        Self { db_url: connection_url }
    }
}