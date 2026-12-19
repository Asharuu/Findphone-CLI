//! BLE Scanner wrapper using `btleplug` (Windows WinRT) for continuous advertisement monitoring.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result, bail};
use btleplug::api::{Central, CentralEvent, CentralState, Manager as _, Peripheral as _, ScanFilter};
use btleplug::platform::{Adapter, Manager};
use futures::StreamExt;
use tokio::task::JoinHandle;

use crate::cache::DeviceCache;
use crate::models::{CachedDevice, DiscoveredDevice, now_timestamp};

type DeviceCallback = Arc<dyn Fn(&DiscoveredDevice) + Send + Sync>;

/// Manages continuous BLE advertisement scanning using `btleplug`.
/// Dispatches incoming advertisements to registered callbacks and updates the local cache.
pub struct BleScanner {
    cache: Arc<Mutex<DeviceCache>>,
    devices: Arc<Mutex<HashMap<String, DiscoveredDevice>>>,
    callbacks: Arc<Mutex<Vec<DeviceCallback>>>,
    adapter: Option<Adapter>,
    event_task: Option<JoinHandle<()>>,
    is_scanning: bool,
}

impl BleScanner {
    pub fn new(cache: DeviceCache) -> Self {
        Self {
            cache: Arc::new(Mutex::new(cache)),
            devices: Arc::new(Mutex::new(HashMap::new())),
            callbacks: Arc::new(Mutex::new(Vec::new())),
            adapter: None,
            event_task: None,
            is_scanning: false,
        }
    }

    /// Registers a listener callback invoked on every incoming BLE advertisement.
    pub fn add_callback<F>(&self, cb: F)
    where
        F: Fn(&DiscoveredDevice) + Send + Sync + 'static,
    {
        let mut guard = self.callbacks.lock().unwrap_or_else(|e| e.into_inner());
        guard.push(Arc::new(cb));
    }

    /// Returns a snapshot of all currently tracked devices.
    pub fn discovered_devices(&self) -> Vec<DiscoveredDevice> {
        let guard = self.devices.lock().unwrap_or_else(|e| e.into_inner());
        guard.values().cloned().collect()
    }

    /// Returns all persisted cached devices sorted by most recently seen.
    pub fn cached_devices(&self) -> Vec<CachedDevice> {
        let guard = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        guard.get_all()
    }

    /// Ingests a discovered BLE advertisement (used both by live scanning and simulated tests).
    pub fn handle_detection(&self, discovered: DiscoveredDevice) {
        dispatch_detection(&self.devices, &self.cache, &self.callbacks, discovered);
    }

    /// Starts continuous BLE advertisement scanning via the system Bluetooth adapter.
    pub async fn start(&mut self) -> Result<()> {
        if self.is_scanning {
            return Ok(());
        }

        let manager = Manager::new()
            .await
            .context("Failed to initialize Bluetooth LE manager")?;
        let adapters = manager
            .adapters()
            .await
            .context("Failed to enumerate Bluetooth LE adapters")?;
        let adapter = adapters
            .into_iter()
            .next()
            .context("No Bluetooth LE adapter found on this system")?;

        if let Ok(CentralState::PoweredOff) = adapter.adapter_state().await {
            bail!("Bluetooth adapter is powered OFF");
        }

        let mut events = adapter
            .events()
            .await
            .context("Failed to subscribe to BLE advertisement event stream")?;

        adapter
            .start_scan(ScanFilter::default())
            .await
            .context("Failed to start BLE scan")?;

        let adapter_clone = adapter.clone();
        let devices = Arc::clone(&self.devices);
        let cache = Arc::clone(&self.cache);
        let callbacks = Arc::clone(&self.callbacks);

        let event_task = tokio::spawn(async move {
            while let Some(event) = events.next().await {
                let peripheral_id = match event {
                    CentralEvent::DeviceDiscovered(id) | CentralEvent::DeviceUpdated(id) => id,
                    _ => continue,
                };

                let Ok(peripheral) = adapter_clone.peripheral(&peripheral_id).await else {
                    continue;
                };
                let Ok(Some(props)) = peripheral.properties().await else {
                    continue;
                };

                let address = props.address.to_string();
                let name = props
                    .local_name
                    .filter(|s| !s.trim().is_empty())
                    .or_else(|| props.advertisement_name.filter(|s| !s.trim().is_empty()));
                let rssi = props.rssi.unwrap_or(-100);
                let service_uuids = props
                    .services
                    .iter()
                    .map(|u| u.to_string().to_ascii_lowercase())
                    .collect();

                let discovered = DiscoveredDevice {
                    address,
                    name,
                    rssi,
                    service_uuids,
                    manufacturer_data: props.manufacturer_data,
                    tx_power: props.tx_power_level,
                    last_seen: now_timestamp(),
                };

                let devices_ref = Arc::clone(&devices);
                let cache_ref = Arc::clone(&cache);
                let callbacks_ref = Arc::clone(&callbacks);

                // Offload blocking JSON cache persistence off Tokio's async worker pool
                let _ = tokio::task::spawn_blocking(move || {
                    dispatch_detection(&devices_ref, &cache_ref, &callbacks_ref, discovered);
                })
                .await;
            }
        });

        self.adapter = Some(adapter);
        self.event_task = Some(event_task);
        self.is_scanning = true;
        Ok(())
    }

    /// Stops BLE advertisement scanning and terminates the event listener task.
    pub async fn stop(&mut self) {
        if !self.is_scanning {
            return;
        }

        if let Some(task) = self.event_task.take() {
            task.abort();
        }
        if let Some(adapter) = self.adapter.take() {
            let _ = adapter.stop_scan().await;
        }
        self.is_scanning = false;
    }
}

fn dispatch_detection(
    devices: &Arc<Mutex<HashMap<String, DiscoveredDevice>>>,
    cache: &Arc<Mutex<DeviceCache>>,
    callbacks: &Arc<Mutex<Vec<DeviceCallback>>>,
    discovered: DiscoveredDevice,
) {
    {
        let mut dev_guard = devices.lock().unwrap_or_else(|e| e.into_inner());
        dev_guard.insert(discovered.address.clone(), discovered.clone());
    }

    {
        let mut cache_guard = cache.lock().unwrap_or_else(|e| e.into_inner());
        cache_guard.update_device(&discovered);
    }

    let cbs: Vec<DeviceCallback> = {
        let cb_guard = callbacks.lock().unwrap_or_else(|e| e.into_inner());
        cb_guard.clone()
    };

    for cb in cbs {
        cb(&discovered);
    }
}
