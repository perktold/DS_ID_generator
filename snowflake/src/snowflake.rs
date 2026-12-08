use std::time::{SystemTime, UNIX_EPOCH};
use zookeeper_client::{Acls, Client, CreateMode, Error, SessionState};

//https://www.epochconverter.com/
//start: 01.01.2026 : 00:00
const CUSTOM_EPOCH: u64 = 1767225600000;

const MAX_SEQUENCE: u64 = (1 << 12) - 1;
const MAX_WORKER_ID: u64 = (1 << 10) - 1;
const MAX_TIMESTAMP: u64 = (1 << 41) - 1;

pub struct Snowflake {
    worker_id: u64,      //10 bits
    sequence: u64,       //12
    last_timestamp: u64, //51
    client: Client,
}
impl Snowflake {
    pub async fn new(client: Client) -> Result<Self, Error> {
        let options = CreateMode::Persistent
            .with_acls(Acls::anyone_all());
        client.mkdir("/workers", &options).await?;

        let options = CreateMode::Ephemeral
            .with_acls(Acls::anyone_all());

        for worker_id in 1..=MAX_WORKER_ID {
            let path = format!("/workers/{}", worker_id);
            match client.create(&path, b"", &options).await {
                Ok(_) => {
                    println!("Worker {} created", worker_id);
                    return Ok(Self {
                        worker_id,
                        sequence: 0,
                        last_timestamp: 0,
                        client,
                    });
                }

                Err(Error::NodeExists) => continue,

                Err(e) => return Err(e),
            }
        }

        Err(Error::NodeExists)
    }
    fn current_timestamp() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64
            - CUSTOM_EPOCH
    }

    fn wait_next_millisecond(&self) -> u64 {
        loop {
            let timestamp = Self::current_timestamp();
            if timestamp > self.last_timestamp {
                return timestamp;
            }
            std::hint::spin_loop(); //avoid copiler removing
        }
    }

    pub fn snowflake(&mut self) -> Result<u64, &'static str> {
        if self.client.state() != SessionState::SyncConnected {
            return Err("ZooKeeper session is unavailable");
        }
        let mut timestamp = Self::current_timestamp();

        // Detect clock rollback
        if timestamp < self.last_timestamp {
            return Err("Clock moved backwards");
        }

        if timestamp == self.last_timestamp {
            if self.sequence == MAX_SEQUENCE {
                timestamp = self.wait_next_millisecond();
                self.sequence = 0;
            } else {
                self.sequence += 1;
            }
        } else {
            self.sequence = 0;
        }

        if timestamp > MAX_TIMESTAMP {
            return Err("Timestamp exceeds 41 bits");
        }

        self.last_timestamp = timestamp;

        let id = (timestamp << 22) | (self.worker_id << 12) | self.sequence;

        Ok(id)
    }

pub fn debug_info(&self) -> String {
    format!(
        r#"{{"worker_id": {}, "sequence": {}, "last_timestamp": {}}}"#,
        self.worker_id,
        self.sequence,
        self.last_timestamp
    )
}}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_uniqueness() {
        let mut generator = Snowflake::new(1);
        let mut ids = HashSet::new();

        for _ in 0..1_000_000 {
            let id = generator.snowflake().unwrap();

            assert!(ids.insert(id), "Duplicate ID: {}", id);
        }
    }
}
