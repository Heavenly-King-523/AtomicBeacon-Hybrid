// SPDX-License-Identifier: GPL-3.0-only
//! Bounded newline JSON protocol over the native USB Serial/JTAG console.
use crate::web::AppState;
use beacon_core::config::{ConfigPatch, TransmitRequest};
use esp_idf_svc::sys::*;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, atomic::Ordering};


pub struct UsbConsole { line: Vec<u8>, discard: bool, enabled: bool }
impl UsbConsole {
    pub fn new() -> Self {
        let mut cfg = usb_serial_jtag_driver_config_t { tx_buffer_size: 2048, rx_buffer_size: 2048 };
        let rc = unsafe { usb_serial_jtag_driver_install(&mut cfg) };
        let enabled = rc == ESP_OK;
        crate::web::log_diagnostic(&format!("[{}] [USB] Native driver install: {}", if enabled { "INFO" } else { "ERROR" }, rc));
        log::info!("[USB] Native USB driver install: {}", rc);
        Self { line: Vec::with_capacity(1024), discard: false, enabled }
    }
    pub fn poll(&mut self, state: &Arc<Mutex<AppState>>) {
        if !self.enabled { return; }
        let mut buf = [0u8; 128];
        let n = unsafe { usb_serial_jtag_read_bytes(buf.as_mut_ptr().cast(), buf.len() as _, 0) };
        if n <= 0 { return; }
        for &b in &buf[..n as usize] {
            if b == b'\n' {
                if !self.discard && self.line.starts_with(b"AB4 ") {
                    if let Ok(v) = serde_json::from_slice::<Value>(&self.line[4..]) {
                        let id = v["id"].as_u64().unwrap_or(0);
                        let result = handle(state, &v);
                        let cmd = v["cmd"].as_str().unwrap_or("");
                        if matches!(cmd, "config" | "time" | "start" | "stop" | "ntp" | "wifi" | "reboot") {
                            crate::web::log_diagnostic(&format!("[{}] [USB] {}: {}", if result.is_ok() { "INFO" } else { "WARN" }, cmd, if result.is_ok() { "OK" } else { "failed" }));
                        }
                        let reply = match result { Ok(data) => json!({"id":id,"ok":true,"data":data}), Err(e) => json!({"id":id,"ok":false,"error":e}) };
                        let response = format!("\nAB4 {}\n", reply);
                        let bytes = response.as_bytes();
                        let mut sent = 0;
                        while sent < bytes.len() {
                            let n = unsafe { usb_serial_jtag_write_bytes(bytes[sent..].as_ptr().cast(), (bytes.len()-sent) as _, 20) };
                            if n <= 0 { break; }
                            sent += n as usize;
                        }
                    }
                }
                self.line.clear(); self.discard = false;
            } else if !self.discard {
                if self.line.len() < 8192 { self.line.push(b); } else { self.line.clear(); self.discard = true; }
            }
        }
    }
}
fn handle(state: &Arc<Mutex<AppState>>, v: &Value) -> Result<Value,String> {
    let mut app = state.lock().map_err(|_| "state lock failed".to_string())?;
    let tx = app.carrier.state.is_transmitting.load(Ordering::Relaxed);
    match v["cmd"].as_str().unwrap_or("") {
        "status" => {
            let now = unsafe { time(core::ptr::null_mut()) } as u64;
            let start = app.carrier.state.transmit_start_sec.load(Ordering::Relaxed) as u64;
            let duration = app.carrier.state.transmit_duration_sec.load(Ordering::Relaxed) as u64;
            Ok(json!({"version":env!("CARGO_PKG_VERSION"),"ip":app.ip_address,"wifi_ssid":app.wifi_ssid,"epoch_sec":now,"clock_valid":now>1700000000,"transmitting":tx,"active_station":if tx {*app.carrier.state.active_station.lock().unwrap() as u8}else{app.config.primary().station as u8},"active_slot_id":if tx {app.carrier.state.active_slot_id.load(Ordering::Relaxed)} else {app.config.primary().id},"remaining_sec":if tx {duration.saturating_sub(now.saturating_sub(start))}else{0},"config":app.config}))
        }
        "config" => {
            if tx { return Err("Stop broadcast before changing configuration".into()); }
            let patch: ConfigPatch = serde_json::from_value(v["patch"].clone()).map_err(|e|e.to_string())?;
            let mut cfg = app.config.clone(); cfg.apply_patch(patch); cfg.wifi.modem_sleep=false;
            if cfg != app.config { let wifi_changed = cfg.wifi != app.config.wifi; app.storage.save_config(&cfg)?; app.config=cfg;
            if wifi_changed && !app.ip_address.is_empty() { crate::wifi::apply_wifi_radio_config(&app.config.wifi); } }
            Ok(json!({"saved":true}))
        }
        "time" => {
            if tx { return Err("Stop broadcast before setting time".into()); }
            let epoch=v["epoch_sec"].as_i64().filter(|t| (1700000000..=2147483647).contains(t)).ok_or("Invalid epoch")?;
            let micros=v["micros"].as_i64().unwrap_or(0).clamp(0,999999);
            let tv=timeval{tv_sec:epoch as _,tv_usec:micros as _};
            if unsafe {settimeofday(&tv,core::ptr::null())} != 0 {return Err("settimeofday failed".into());}
            Ok(json!({"clock_set":true}))
        }
        "start" => {
            if tx {return Err("Already transmitting".into());}
            if crate::ota::is_ota_in_progress(){return Err("OTA active".into());}
            if unsafe {time(core::ptr::null_mut())} < 1700000000 {return Err("Set clock first".into());}
            let minutes=v["minutes"].as_u64().filter(|m|(1..=120).contains(m)).ok_or("Duration must be 1–120 minutes")?;
            let req: TransmitRequest = serde_json::from_value(v.clone()).map_err(|e|e.to_string())?;
            if let Some(id) = req.slot_id { if app.config.find_slot(id).is_none() { return Err("Unknown slot".into()); } }
            if req.station.is_some_and(|st| beacon_core::protocols::TimeStation::from_u8(st).is_none()) { return Err("Unknown station".into()); }
            let slot=app.config.slot_for_manual_broadcast(Some(&req));
            let carousel=req.is_carousel();
            app.carrier.start_slot(&app.config,&slot,if carousel {None} else {Some(minutes as u32*60)},"usb",carousel);
            Ok(json!({"transmitting":true}))
        }
        "stop" => {app.carrier.stop(false); Ok(json!({"stopped":true}))}
        "ntp" => {app.sntp.as_ref().ok_or("NTP unavailable")?.request_sync(); Ok(json!({"requested":true}))}
        "setup_ap" => { if tx || crate::ota::is_ota_in_progress() { return Err("Stop broadcast / OTA first".into()); } app.storage.set_force_ap(true)?; Ok(json!({"reboot_required":true})) }
        "wifi" => {
            if tx {return Err("Stop broadcast first".into());}
            let ssid=v["ssid"].as_str().filter(|s|!s.is_empty()&&s.len()<=32&&!s.contains('\0')).ok_or("Invalid SSID")?;
            let pass=v["password"].as_str().unwrap_or("");
            if pass.contains('\0') || (!pass.is_empty() && !(8..=63).contains(&pass.len())) {return Err("Invalid password length".into());}
            app.storage.save_wifi(ssid,pass)?; Ok(json!({"saved":true,"reboot_required":true}))
        }
        "reboot" => {if tx || crate::ota::is_ota_in_progress(){return Err("Stop broadcast / OTA first".into());} std::thread::spawn(||{std::thread::sleep(std::time::Duration::from_millis(1000));unsafe{esp_restart()}});Ok(json!({"rebooting":true}))}
        "logs" => Ok(json!({"logs":crate::web::usb_logs()})),
        "logs_clear" => { crate::web::clear_diagnostic_logs(); Ok(json!({"cleared":true})) },
        _ => Err("Unknown command".into())
    }
}
