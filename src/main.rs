use std::time::Duration;
use tokio::time::{sleep, timeout};
use tokio::sync::mpsc;
use tracing::{info, Level};
use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_max_level(Level::INFO).init();


    // raft-like workers sending heartbeats 
    let (tx, mut rx) = mpsc::channel::<String>(32);

    let  mut handles = vec![];
    for i in 0..10 {
        let tx_clone = tx.clone();
        let handle = tokio::spawn(async move {
            sleep(Duration::from_millis(100 + i * 30)).await;
            let msg = format!("Worker {} heartbeat sent", i);
            let _ = tx_clone.send(msg).await;
            i
        });
        handles.push(handle);
    }


    // join! demo(two simple futures running concurrently)
    let task_a = async { sleep(Duration::from_millis(150)).await; "Task A done"};
    let task_b = async { sleep(Duration::from_millis(150)).await; "Task B done"};
    let (res_a, res_b) = tokio::join!(task_a, task_b);
    info!("join result: {} | {}", res_a, res_b);

    // select! + timeout (Raft election primitive)
    let long = async { sleep(Duration::from_secs(2)).await; "done"};
    match timeout(Duration::from_millis(150), long).await {
        Ok(_) => info!("Long task finished early (unexpected)"),
        Err(_) => info!("Timeout worked - perfect for leader election"),
    }

    // Drain the channel 
    for _ in 0..10 {
        if let Some(msg) = rx.recv().await {
            info!("Received: {}", msg);
        }
    }

    info!("Day-2 shipped - Tokio primitives in action!")


}