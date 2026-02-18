use std::path::Path;

use google_cloud_auth::credentials::service_account;
use google_cloud_compute_v1::client::Instances;
use google_cloud_compute_v1::model::{
    AttachedDisk, AttachedDiskInitializeParams, Instance, NetworkInterface,
};
use google_cloud_lro::Poller;
use thiserror::Error;

use crate::logger::{LogLevel, log};

const COMPONENT: &str = "MachineManager";

#[derive(Error, Debug)]
pub enum MachineManagerError {
    #[error("auth: {0}")]
    Auth(String),
    #[error("client: {0}")]
    Client(String),
    #[error("wait: {0}")]
    Wait(String),
}

#[derive(Clone)]
pub struct MachineManager {
    client: Instances,
    project_id: String,
    zone: String,
}

impl MachineManager {
    pub async fn new(
        key_path: impl AsRef<Path>,
        project_id: &str,
        zone: &str,
    ) -> Result<Self, MachineManagerError> {
        let key_path_ref = key_path.as_ref();
        log(
            COMPONENT,
            LogLevel::Info,
            &format!(
                "Initializing client for project='{project_id}', zone='{zone}', credentials='{}'",
                key_path_ref.display()
            ),
        );

        let json = tokio::fs::read_to_string(key_path_ref).await.map_err(|e| {
            let msg = format!(
                "failed to read credentials from {}: {}",
                key_path_ref.display(),
                e
            );
            log(COMPONENT, LogLevel::Error, &msg);
            MachineManagerError::Auth(msg)
        })?;

        log(
            COMPONENT,
            LogLevel::Info,
            "Loaded credential JSON from disk",
        );

        let key: serde_json::Value = serde_json::from_str(&json).map_err(|e| {
            let msg = format!("failed to parse credentials JSON: {e}");
            log(COMPONENT, LogLevel::Error, &msg);
            MachineManagerError::Auth(msg)
        })?;

        let creds = service_account::Builder::new(key).build().map_err(|e| {
            let msg = format!("failed to build service account credentials: {e}");
            log(COMPONENT, LogLevel::Error, &msg);
            MachineManagerError::Auth(msg)
        })?;

        log(
            COMPONENT,
            LogLevel::Info,
            "Service account credentials initialized",
        );

        let client = Instances::builder()
            .with_credentials(creds)
            .build()
            .await
            .map_err(|e| {
                let msg = format!("failed to build compute instances client: {e}");
                log(COMPONENT, LogLevel::Error, &msg);
                MachineManagerError::Client(msg)
            })?;

        log(
            COMPONENT,
            LogLevel::Info,
            "Compute instances client initialized successfully",
        );

        Ok(Self {
            client,
            project_id: project_id.to_string(),
            zone: zone.to_string(),
        })
    }

    pub async fn build(
        &self,
        instance_name: String,
        machine_type: String,
        source_image: String,
    ) -> Result<(), MachineManagerError> {
        let machine_type_uri = format!(
            "zones/{}/machineTypes/{}",
            self.zone,
            machine_type.trim_matches('/')
        );
        log(
            COMPONENT,
            LogLevel::Info,
            &format!(
                "Building instance='{}' machine_type='{}' source_image='{}'",
                instance_name, machine_type_uri, source_image
            ),
        );
        let init = AttachedDiskInitializeParams::default().set_source_image(source_image);

        let boot_disk = AttachedDisk::new()
            .set_boot(true)
            .set_auto_delete(true)
            .set_initialize_params(init)
            .set_type("PERSISTENT");

        let mut instance = Instance::default();
        instance.name = Some(instance_name.clone());
        instance.machine_type = Some(machine_type_uri);
        instance.disks = vec![boot_disk];
        instance.network_interfaces = vec![NetworkInterface::default()];

        self.client
            .insert()
            .set_project(self.project_id.clone())
            .set_zone(self.zone.clone())
            .set_body(instance)
            .poller()
            .until_done()
            .await
            .map_err(|e| {
                let msg = format!("build operation failed while waiting for completion: {e}");
                log(COMPONENT, LogLevel::Error, &msg);
                MachineManagerError::Wait(msg)
            })?;

        log(
            COMPONENT,
            LogLevel::Info,
            &format!("Instance '{}' built successfully", instance_name),
        );

        Ok(())
    }

    pub async fn start_instance(&self, instance_name: &str) -> Result<(), MachineManagerError> {
        log(
            COMPONENT,
            LogLevel::Info,
            &format!(
                "Starting instance='{}' in project='{}', zone='{}'",
                instance_name, self.project_id, self.zone
            ),
        );

        if instance_name.trim().is_empty() {
            log(
                COMPONENT,
                LogLevel::Warn,
                "Instance name is empty or whitespace",
            );
        }

        self.client
            .start()
            .set_project(self.project_id.clone())
            .set_zone(self.zone.clone())
            .set_instance(instance_name.to_string())
            .poller()
            .until_done()
            .await
            .map_err(|e| {
                let msg = format!("start operation failed while waiting for completion: {e}");
                log(COMPONENT, LogLevel::Error, &msg);
                MachineManagerError::Wait(msg)
            })?;

        log(
            COMPONENT,
            LogLevel::Info,
            &format!("Instance '{}' started successfully", instance_name),
        );

        Ok(())
    }
}
