use serialport::SerialPort;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::task;

pub struct LoraNode {
    port: Arc<Mutex<Option<Box<dyn SerialPort>>>>,
    port_name: String,
}

impl LoraNode {
    pub fn new(port_name: &str) -> Self {
        // Attempt to connect immediately, but if it fails, we store None
        // so it doesn't crash.
        let port = match serialport::new(port_name, 9600)
            .timeout(Duration::from_millis(100))
            .open()
        {
            Ok(p) => Some(p),
            Err(e) => {
                eprintln!("Warning: Failed to open serial port {}: {}", port_name, e);
                None
            }
        };

        Self {
            port: Arc::new(Mutex::new(port)),
            port_name: port_name.to_string(),
        }
    }

    pub async fn send_alert(&self, alert_type: &str, lat: f32, lon: f32, confidence: u8) {
        // Format as a highly compact comma-separated string (e.g., F,45.12,24.33,95\n)
        let payload = format!("{},{:.2},{:.2},{}\n", alert_type, lat, lon, confidence);
        
        let port_arc = self.port.clone();
        let port_name = self.port_name.clone();

        // Use spawn_blocking since writing to a standard serialport is a blocking I/O operation
        let _ = task::spawn_blocking(move || {
            let mut port_guard = port_arc.lock().unwrap();

            // Try to recover the port if it's currently closed
            if port_guard.is_none() {
                match serialport::new(&port_name, 9600)
                    .timeout(Duration::from_millis(100))
                    .open()
                {
                    Ok(p) => {
                        *port_guard = Some(p);
                        println!("Recovered serial connection on {}", port_name);
                    }
                    Err(_) => {
                        eprintln!("Error: LoRa transmitter not connected. Message dropped: {}", payload.trim());
                        return;
                    }
                }
            }

            // Write the payload to the port
            if let Some(ref mut p) = *port_guard {
                if let Err(e) = p.write_all(payload.as_bytes()) {
                    eprintln!("Error writing to serial port: {}. Dropping port.", e);
                    // Drop the port so we attempt to reconnect next time
                    *port_guard = None;
                } else {
                    println!("LoRa Tx: {}", payload.trim());
                }
            }
        }).await;
    }
}
