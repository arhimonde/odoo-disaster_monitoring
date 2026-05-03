mod inference_listener;
mod lora_transmitter;

use inference_listener::start_zmq_listener;
use lora_transmitter::LoraNode;

#[tokio::main]
async fn main() {
    println!("Initializing Off-Grid Disaster Monitoring System...");

    // Initialize the LoRa module wrapper
    let lora = LoraNode::new("/dev/ttyUSB0");

    // Initialize the ZMQ listener thread
    let mut rx = start_zmq_listener("tcp://127.0.0.1:5555");

    println!("Listening for YOLO events from Python...");

    // Process incoming inference events asynchronously
    while let Some(event) = rx.recv().await {
        let is_target_event = event.event == "smoke" || event.event == "fire";
        
        if is_target_event && event.confidence > 80 {
            println!(
                "[ALERT] Actionable '{}' event detected (confidence: {}%). Dispatching...",
                event.event, event.confidence
            );

            // Map event type to a compact single-character code
            let alert_code = match event.event.as_str() {
                "smoke" => "S",
                "fire"  => "F",
                _       => "U",
            };

            // Hardcoded dummy GPS coordinates
            let dummy_lat = 45.12;
            let dummy_lon = 24.33;

            // Trigger the LoRa transmission asynchronously
            lora.send_alert(alert_code, dummy_lat, dummy_lon, event.confidence).await;
            
            println!(">> Radio packet transmitted successfully.\n");
        } else if is_target_event {
            println!("Ignored '{}' event due to low confidence ({}%)", event.event, event.confidence);
        }
    }
}
