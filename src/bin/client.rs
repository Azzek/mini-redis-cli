use std::io::stdin;
use std::sync::Arc;
use tokio::sync::Mutex;
use mini_redis::client;

#[tokio::main]
async fn main() {
    let redis_client = client::connect("127.0.0.1:6380").await.unwrap();
    let client = Arc::new(Mutex::new(redis_client));

    loop {
        println!("Select action:");
        println!("1. set value");
        println!("2. get value");
        println!("3. quit");

        let mut choice = String::new();
        stdin().read_line(&mut choice).expect("Can't read choice.");

        match choice.trim() {
            "1" => {
                let client = client.clone();
                tokio::spawn(async move {
                    println!("Type key: ");
                    let mut key_buf = String::new();
                    stdin().read_line(&mut key_buf).expect("Can't read key.");

                    println!("Type value: ");
                    let mut value_buf = String::new();
                    stdin().read_line(&mut value_buf).expect("Can't read value.");

                    let mut c = client.lock().await;
                    println!("Sending SET to Redis...");
                    c.set(key_buf.trim(), value_buf.trim().to_string().into()).await.unwrap();
                    println!("Successfully SET the value.");
                })
                .await
                .unwrap();
            }

            "2" => {
                let client = client.clone();
                tokio::spawn(async move {
                    println!("Type key: ");
                    let mut key_buf = String::new();
                    stdin().read_line(&mut key_buf).expect("Can't read key.");

                    let mut c = client.lock().await;
                    match c.get(key_buf.trim()).await.unwrap() {
                        Some(value) => println!("Got value: {:?}", value),
                        None => println!("Key not found."),
                    }
                })
                .await
                .unwrap();
            }

            "3" => {
                println!("Bye!");
                break;
            }

            _ => println!("Wrong choice."),
        }
    }
}