use anyhow::{Result, anyhow};
use cpal::traits::HostTrait;
use cpal::{Device, DeviceId, HostId};
use log::info;
use std::str::FromStr;
use std::sync::{Arc, Mutex, OnceLock};

/// A process wide cpal Host, so we're not establishing new connections for every
/// lookup.
//static HOST: OnceLock<cpal::Host> = OnceLock::new();
static HOST: Mutex<Option<Arc<cpal::Host>>> = Mutex::new(None);
static HOST_ID: OnceLock<HostId> = OnceLock::new();

/// The shared audio host, created lazily on first use.
pub(crate) fn host() -> Result<Arc<cpal::Host>> {
    let mut slot = HOST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(host) = slot.as_ref() {
        return Ok(host.clone());
    }

    let host = match HOST_ID.get() {
        Some(id) => {
            info!("Re-establishing Audio Host..");
            cpal::host_from_id(*id).map_err(|e| anyhow!("Audio Host Unavailable: {e}"))?
        }
        None => {
            #[cfg(target_os = "linux")]
            let host = cpal::host_from_id(HostId::PulseAudio)
                .map_err(|e| anyhow!("Failed to Open PulseAudio host: {e}"))?;

            #[cfg(not(target_os = "linux"))]
            let host = cpal::default_host();

            let _ = HOST_ID.set(host.id());
            host
        }
    };

    let host = Arc::new(host);
    *slot = Some(host.clone());
    Ok(host)
}

pub(crate) fn check_host() {
    // Cheap check to see if we're still talking to the host or if something's gone wrong
    if host().is_ok_and(|host| host.devices().is_ok()) {
        return;
    }

    // Grab the old host, and drop a warning if it was there, but is gone
    let old = HOST.lock().unwrap_or_else(|e| e.into_inner()).take();
    if old.is_some() {
        info!("Audio host is no longe responding, dicarding..");
    }
    drop(old)
}

pub struct CpalConfiguration {}

impl CpalConfiguration {
    pub(crate) fn get_device(device: Option<String>, input: bool) -> Result<Device> {
        let host = host()?;

        if let Some(device) = device {
            let id = DeviceId::from_str(&device)?;
            if let Some(device) = host.device_by_id(&id) {
                return Ok(device);
            }
        }

        info!("Finding Default Device..");
        let dev = if input {
            host.default_input_device()
        } else {
            host.default_output_device()
        };
        dev.ok_or_else(|| anyhow!("Failed to Locate Default Device"))
    }
}
