mod logger;
mod gcloud_utils;

use gcloud_utils::machine_manager::MachineManager;

#[tokio::main]
async fn main() {
    let manager = MachineManager::new("service-account.fake.json", "my-project", "us-central1-a")
        .await
        .expect("Failed to init manager");

    if let Err(e) = manager.start_instance("worker-node-01").await {
        eprintln!("Error: {}", e);
    }
}
