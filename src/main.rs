use std::env;
use std::net::{TcpStream, ToSocketAddrs};
use std::thread;
use std::time::{Duration, Instant};

fn print_banner() {
    println!("====================================================");
    println!("      FERROUS-SCAN v1.0.0 [RUST NATIVE ENGINE]      ");
    println!("====================================================");
}

fn check_port(host: &str, port: u16, timeout_ms: u64) -> Option<f64> {
    let addr_str = format!("{}:{}", host, port);
    let addr = addr_str.to_socket_addrs().ok()?.next()?;
    let start = Instant::now();
    if TcpStream::connect_timeout(&addr, Duration::from_millis(timeout_ms)).is_ok() {
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        Some(elapsed)
    } else {
        None
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 || args[1] == "--help" || args[1] == "-h" {
        print_banner();
        println!("Usage:");
        println!("  ferrous-scan <host>              Scan common service ports");
        println!("  ferrous-scan <host> <port>       Probe a specific TCP port");
        println!("  ferrous-scan --version           Show version info");
        return;
    }

    if args[1] == "--version" || args[1] == "-v" {
        println!("ferrous-scan v1.0.0 (Rust 2021)");
        return;
    }

    let host = args[1].clone();
    print_banner();
    println!("[*] Target Host : {}", host);

    let ports: Vec<u16> = if args.len() >= 3 {
        match args[2].parse::<u16>() {
            Ok(p) => vec![p],
            Err(_) => {
                eprintln!("[!] Error: Invalid port number '{}'", args[2]);
                std::process::exit(1);
            }
        }
    } else {
        vec![21, 22, 25, 53, 80, 110, 143, 443, 445, 3306, 3389, 5432, 8080, 8443]
    };

    println!("[*] Probing {} port(s) concurrently...\n", ports.len());
    let scan_start = Instant::now();

    let mut handles = Vec::new();
    for port in ports {
        let target_host = host.clone();
        handles.push(thread::spawn(move || {
            (port, check_port(&target_host, port, 400))
        }));
    }

    let mut open_count = 0;
    for handle in handles {
        if let Ok((port, Some(latency))) = handle.join() {
            println!("  [OPEN] Port {:<5} -> {:.2} ms", port, latency);
            open_count += 1;
        }
    }

    println!(
        "\n[✔] Scan complete in {:.2} ms ({} open port(s) found).",
        scan_start.elapsed().as_secs_f64() * 1000.0,
        open_count
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_host_returns_none() {
        assert!(check_port("invalid.localhost.test", 65534, 50).is_none());
    }
}
