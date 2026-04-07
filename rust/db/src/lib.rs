use diesel::{Connection, PgConnection};

pub mod schema;
pub struct Store{
    pub conn : PgConnection
}

impl Default for Store{
    fn default() -> Self{
        let connection =  PgConnection::establish(database_url)
        Self { conn }
    }
}

impl Store{
    pub fn create_website(&self){
        
    }

    pub fn get_website(){

    }
}