use serde::Deserialize;
use tokio::sync::mpsc;
use tokio::task;

#[derive(Debug, Deserialize)]
pub struct InferenceEvent {
    pub event: String,
    pub confidence: u8,
}

pub fn start_zmq_listener(address: &str) -> mpsc::Receiver<InferenceEvent> {
    let (tx, rx) = mpsc::channel(100);
    let addr = address.to_string();

    task::spawn_blocking(move || {
        let context = zmq::Context::new();
        let subscriber = context.socket(zmq::SUB).expect("Failed to create ZMQ SUB socket");
        
        // As requested: "bound to tcp://127.0.0.1:5555"
        subscriber.bind(&addr).expect("Failed to bind ZMQ socket");
        
        // Subscribe to all messages (empty filter)
        subscriber.set_subscribe(b"").expect("Failed to subscribe to topics");

        println!("ZMQ SUB Listener bound and waiting on {}", addr);

        loop {
            // Block and wait for messages from the Python YOLO process
            match subscriber.recv_string(0) {
                Ok(Ok(msg_str)) => {
                    match serde_json::from_str::<InferenceEvent>(&msg_str) {
                        Ok(event) => {
                            // Forward the parsed event to the async tokio main loop
                            if tx.blocking_send(event).is_err() {
                                println!("Receiver dropped, stopping ZMQ listener.");
                                break;
                            }
                        }
                        Err(e) => {
                            eprintln!("Failed to parse YOLO JSON: {} - Error: {}", msg_str, e);
                        }
                    }
                }
                Ok(Err(_)) => {
                    eprintln!("Failed to read string from ZMQ message.");
                }
                Err(e) => {
                    eprintln!("ZMQ receive error: {}", e);
                }
            }
        }
    });

    rx
}
