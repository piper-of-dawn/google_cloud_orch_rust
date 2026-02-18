# Gcloud Rust Docs (Compute Engine)

This project uses the **new generated Google Cloud Rust clients**:

- `google-cloud-compute-v1 = 2.2.0`
- `google-cloud-auth = 1.6`
- `google-cloud-lro = 1.3`

## 1. Important API Shape Change

If you see errors like:

- `no Client in google_cloud_compute_v1::client`
- `no ClientConfig in google_cloud_compute_v1::client`

that means you are using old examples.

### Old style (does not work in v2)

```rust
use google_cloud_compute_v1::client::{Client, ClientConfig};
```

### New style (works)

Use resource-specific clients:

```rust
use google_cloud_compute_v1::client::Instances;
```

And call methods via request builders:

```rust
instances
    .start()
    .set_project("my-project")
    .set_zone("us-central1-a")
    .set_instance("worker-node-01")
    .poller()
    .until_done()
    .await?;
```

## 2. Dependencies

`Cargo.toml`:

```toml
[dependencies]
google-cloud-auth = "1.6"
google-cloud-compute-v1 = "2.2.0"
google-cloud-lro = "1.3"
serde_json = "1"
tokio = { version = "1", features = ["full"] }
thiserror = "2"
```

## 3. Authentication (Service Account JSON)

You build credentials from service-account JSON, then pass them into `Instances::builder()`.

```rust
use google_cloud_auth::credentials::service_account;
use google_cloud_compute_v1::client::Instances;

let json = tokio::fs::read_to_string("service-account.json").await?;
let key: serde_json::Value = serde_json::from_str(&json)?;

let creds = service_account::Builder::new(key).build()?;

let instances = Instances::builder()
    .with_credentials(creds)
    .build()
    .await?;
```

## 4. Start a VM and Wait for Completion

```rust
use google_cloud_lro::Poller;

instances
    .start()
    .set_project("my-project")
    .set_zone("us-central1-a")
    .set_instance("worker-node-01")
    .poller()
    .until_done()
    .await?;
```

Notes:

- `start().send().await` returns an operation object.
- `poller().until_done().await` is the simplest way to wait for completion.

## 5. Common Operations Pattern

Most methods follow this shape:

1. Choose the client (for VM operations, `Instances`).
2. Choose the operation (`start`, `stop`, `get`, `list`, etc.).
3. Set required fields (`project`, `zone`, `instance`, ...).
4. Call `.send().await` for direct response, or `.poller().until_done().await` for long-running operations.

### Example: stop

```rust
instances
    .stop()
    .set_project(project_id)
    .set_zone(zone)
    .set_instance(instance_name)
    .poller()
    .until_done()
    .await?;
```

### Example: get

```rust
let vm = instances
    .get()
    .set_project(project_id)
    .set_zone(zone)
    .set_instance(instance_name)
    .send()
    .await?;
```

## 6. Your Project Structure (Current)

- `src/gcloud_utils/auth.rs`: `VmManager`, credentials setup, `start_instance`.
- `src/main.rs`: creates `VmManager` and starts VM.

## 7. Troubleshooting

### `E0432 unresolved imports Client / ClientConfig`

Cause: outdated import path from old SDK examples.

Fix: replace with resource client imports, such as:

```rust
use google_cloud_compute_v1::client::Instances;
```

### Auth errors when building credentials

Check:

- `service-account.json` file path is correct.
- File has valid JSON.
- Service account has Compute Engine permissions (for start/stop instance).

### Permission denied during start/stop

Grant the service account appropriate IAM role(s), for example compute instance admin permissions for your use case.

## 8. Minimal End-to-End Snippet

```rust
use google_cloud_auth::credentials::service_account;
use google_cloud_compute_v1::client::Instances;
use google_cloud_lro::Poller;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let json = tokio::fs::read_to_string("service-account.json").await?;
    let key: serde_json::Value = serde_json::from_str(&json)?;
    let creds = service_account::Builder::new(key).build()?;

    let instances = Instances::builder()
        .with_credentials(creds)
        .build()
        .await?;

    instances
        .start()
        .set_project("my-project")
        .set_zone("us-central1-a")
        .set_instance("worker-node-01")
        .poller()
        .until_done()
        .await?;

    Ok(())
}
```

---

If you want, next I can add `stop_instance`, `get_instance`, and `instance_exists` methods directly into `src/gcloud_utils/auth.rs` using the same pattern.
