use create ::logger::log;
use std::net::UdpSocket;
use std::time::{duration::Duration, Instant};

const DOCODE_DEADLINE_MS: u64 = 3;
const MAX_CONSECUTIVE_FAILURES: u32 = 3;

pub struct TelemetryReceiver {
    pub consecutive_failures: u32,
    pub total_packets: u32,
    pub dropped_packets: u32,
}

impl TelemetryReceiver {
    pub fn new() -> Self {
        TelemetryReceiver {
            consecutive_failures: 0,
            total_packets: 0,
            dropped_packets: 0,
        }
    }

    pub fn receive_and_decode(&mut self, socket: &UdpSocket) -> Option<String>{
        let mut buf = [0u8; 1024];

        socket.set_read_timeout(Some(Duration::from_millis(100))).unwrap();

        let receive_time = Instant::now();

        match socket.recv_from(&mut buf) {
            Ok((size, src)) => {
                self.total_packets += 1;

                let decode_start = Instant::now();
                let decode = String::from_utf8_lossy(&buf[..size]).to_string();
                let decode_duration = decode_start.elapsed().as_millis();

                let reception_latency = receive_time.elapsed().as_millis();

                if decode_duration > DECODE_DEADLINE_MS as u128 {
                    log("TELEMETRY", &format!(
                        "DEADLINE MISSED - Decode took {}ms (limit: {}ms) from {}",
                        decode_duration, DECODE_DEADLINE_MS, src
                    ));
                } else {
                    log("TELEMETRY", &format!(
                        "Packet received from {} - Decode time: {}ms, Reception latency: {}ms",
                        decode_duration, src, reception_latency
                    ));
                }

                self.consecutive_failures = 0;
                Some(decode)
            }
            Err(_) => {
                self.consecutive_failures += 1;
                self.dropped_packets += 1;

                log("TELEMETRY", &format!(
                    "Packet missing/delayed | Consecutive failures: {}/{}",
                    self.consecutive_failures, MAX_CONSECUTIVE_FAILURES
                ));

                self.trigger_rerequest();

                if self.consecutive_failures >= MAX_CONSECUTIVE_FAILURES {
                    log("TELEMETRY", "Maximum consecutive failures reached. Consider resetting connection or alerting user.");
                }
                None
            }
        }
    }

    fn trigger_rerequest(&self) {
        log("TELEMETRY", "Triggering re-request for missing telemetry data.");
    }

    pub fn print_stats(&self) {
        log("TELEMETRY", &format!(
            "Stats | Total: {} | Dropped: {} | Success Rate: {:.1}%",
            self.total_packets,
            self.dropped_packets,
            if self.total_packets > 0 {
                ((self.total_packets - self.dropped_packets) as f64 / self.total_packets as f64) * 100.0
            } else {0.0}
        ));
    }
}

pub fn start_telemetry(port: u16) -> UdpSocket {
    let socket = UdpSocket::bind(format!("127.0.0.1:{}", port))
        .expect("Failed to bind telemetry socket");
    log("TELEMETRY", &format!("Listening for telemetry on port {}", port));
    socket
}
