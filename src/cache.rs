use anyhow::Result;
use redis::{Client, aio::MultiplexedConnection};
use serde::{Serialize, de::DeserializeOwned};

#[derive(Clone)]
pub struct Cache {
    connection: MultiplexedConnection,
}

impl Cache {
    pub async fn new(redis_url: &str) -> Result<Self> {
        let client = Client::open(redis_url)?;
        let connection = client.get_multiplexed_async_connection().await?;
        
        Ok(Cache { connection })
    }

    pub async fn get<T>(&mut self, key: &str) -> Result<Option<T>>
    where
        T: DeserializeOwned,
    {
        use redis::AsyncCommands;
        
        let value: Option<String> = self.connection.get(key).await?;
        match value {
            Some(v) => Ok(Some(serde_json::from_str(&v)?)),
            None => Ok(None),
        }
    }

    pub async fn set<T>(&mut self, key: &str, value: &T, expiration_seconds: Option<u64>) -> Result<()>
    where
        T: Serialize,
    {
        use redis::AsyncCommands;
        
        let serialized = serde_json::to_string(value)?;
        
        match expiration_seconds {
            Some(exp) => {
                self.connection.set_ex::<_, _, ()>(key, serialized, exp).await?;
            }
            None => {
                self.connection.set::<_, _, ()>(key, serialized).await?;
            }
        }
        
        Ok(())
    }

    pub async fn delete(&mut self, key: &str) -> Result<()> {
        use redis::AsyncCommands;
        self.connection.del::<_, ()>(key).await?;
        Ok(())
    }

    pub async fn exists(&mut self, key: &str) -> Result<bool> {
        use redis::AsyncCommands;
        let exists: bool = self.connection.exists(key).await?;
        Ok(exists)
    }
}
