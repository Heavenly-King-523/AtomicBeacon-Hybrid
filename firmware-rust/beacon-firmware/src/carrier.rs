// SPDX-License-Identifier: GPL-3.0-only
// Copyright (c) 2026 Robert Longbottom (@thomaslr)
// Commercial licensing available — see LICENSE for details.

//! RF Carrier Generation & 50ms Pulse Modulator for GPIO 1.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use beacon_core::config::{AppConfig, BroadcastSlot};
use beacon_core::phase::{generate_phase_frame, PhaseFrame};
use beacon_core::protocols::{
    generate_frame_for_mode, get_tick_level, TimeMode, TimeStation, ALL_STATIONS, TIMEPROTO_MAX_LEVEL_BYTES,
    TOTAL_FRAME_TICKS,
};
use esp_idf_svc::sys::{
    esp_timer_create, esp_timer_create_args_t, esp_timer_handle_t, esp_timer_start_periodic,
    esp_timer_stop, ledc_channel_config, ledc_channel_config_t, ledc_channel_t_LEDC_CHANNEL_0,
    ledc_mode_t_LEDC_LOW_SPEED_MODE, ledc_set_duty, ledc_timer_bit_t_LEDC_TIMER_8_BIT, ledc_timer_bit_t_LEDC_TIMER_1_BIT, ledc_get_freq,
    ledc_timer_config, ledc_timer_config_t, ledc_timer_t_LEDC_TIMER_0, ledc_update_duty, ledc_set_duty_with_hpoint,
};
use log::info;
use crate::pins::PIN_ANTENNA;

pub struct CarrierState {
    pub is_transmitting: AtomicBool,
    pub active_station: Mutex<TimeStation>,
    pub carrier_freq_hz: AtomicU32,
    pub tick_buffer: Mutex<[u8; TIMEPROTO_MAX_LEVEL_BYTES]>,
    pub current_tick_idx: AtomicUsize,
    phase_frame: Mutex<Option<(TimeStation, u64, PhaseFrame)>>,
    pub transmit_start_sec: AtomicU32,
    pub transmit_duration_sec: AtomicU32,
    pub active_slot_id: AtomicU8,
    pub active_slot_name: Mutex<String>,
    pub active_time_mode: Mutex<TimeMode>,
    pub active_gmt_offset_min: Mutex<i32>,
    pub trigger_source: Mutex<String>,

    // Carousel state
    pub carousel_enabled: AtomicBool,
    pub carousel_stations: Mutex<Vec<TimeStation>>,
    pub carousel_stage_idx: AtomicUsize,
    pub stage_start_sec: AtomicU32,
    pub stage_duration_sec: AtomicU32,
}

static WEAK_WWVB: AtomicBool = AtomicBool::new(false);
static mut GLOBAL_STATE: Option<Arc<CarrierState>> = None;
static mut TIMER_HANDLE: esp_timer_handle_t = core::ptr::null_mut();
static mut PHASE_TIMER_HANDLE: esp_timer_handle_t = core::ptr::null_mut();
static PHASE_READY: AtomicBool = AtomicBool::new(false);
static LAST_PHASE_OUTPUT: AtomicU32 = AtomicU32::new(u32::MAX);
static PHASE_OUTPUT_LOCK: Mutex<()> = Mutex::new(());

// Separate high-rate task-dispatched timer; legacy AM remains at 50 ms.
// Wall time sampling avoids accumulating phase-envelope drift when an
// individual software timer tick is delayed. RF phase fidelity still
// requires scope/SDR measurements (this is not a calibrated transmitter).
unsafe extern "C" fn on_phase_timer_callback(_arg: *mut core::ffi::c_void) {
    let Some(ref state) = GLOBAL_STATE else { return };
    if !state.is_transmitting.load(Ordering::Relaxed) || !PHASE_READY.load(Ordering::Relaxed) { return; }
    let station = *state.active_station.lock().unwrap();
    if !station.phase_modulated() { return; }

    let mut tv = esp_idf_svc::sys::timeval { tv_sec: 0, tv_usec: 0 };
    esp_idf_svc::sys::gettimeofday(&mut tv, core::ptr::null_mut());
    let shifted_us = tv.tv_sec as u64 * 1_000_000 + tv.tv_usec as u64
        + if station == TimeStation::Als162 { 50_000 } else { 0 };
    let epoch = shifted_us / 60_000_000 * 60;
    let elapsed_us = (shifted_us % 60_000_000) as u32;
    let rf = {
        let mut cache = state.phase_frame.lock().unwrap();
        if !cache.as_ref().is_some_and(|(st, when, _)| *st == station && *when == epoch) {
            let mode = *state.active_time_mode.lock().unwrap();
            let offset = *state.active_gmt_offset_min.lock().unwrap();
            *cache = generate_phase_frame(station, epoch, mode, offset, 0)
                .map(|frame| (station, epoch, frame));
        }
        let Some((_, _, frame)) = cache.as_ref() else { return };
        frame.at(elapsed_us)
    };
    let duty = if rf.carrier { 128 } else { 0 };
    // Center PM around 64/256 of a carrier period so +/-1 radian
    // never wraps the duty pulse. OMA uses exactly half-period reversal.
    let hpoint = if station == TimeStation::Oma {
        if rf.phase_rad == 0.0 { 0 } else { 128 }
    } else {
        (64.0 - rf.phase_rad * (256.0 / core::f32::consts::TAU)).round() as u32
    };
    let output = (duty << 8) | hpoint;
    let _guard = PHASE_OUTPUT_LOCK.lock().unwrap();
    if !state.is_transmitting.load(Ordering::Relaxed) { return; }
    if LAST_PHASE_OUTPUT.swap(output, Ordering::Relaxed) != output {
        let rc = ledc_set_duty_with_hpoint(ledc_mode_t_LEDC_LOW_SPEED_MODE,
            ledc_channel_t_LEDC_CHANNEL_0, duty, hpoint);
        if rc == 0 { ledc_update_duty(ledc_mode_t_LEDC_LOW_SPEED_MODE, ledc_channel_t_LEDC_CHANNEL_0); }
        else {
            PHASE_READY.store(false, Ordering::Relaxed);
            ledc_set_duty(ledc_mode_t_LEDC_LOW_SPEED_MODE, ledc_channel_t_LEDC_CHANNEL_0, 0);
            ledc_update_duty(ledc_mode_t_LEDC_LOW_SPEED_MODE, ledc_channel_t_LEDC_CHANNEL_0);
            crate::web::log_diagnostic("[ERROR] [RF] phase PWM update failed; carrier stopped");
        }
    }
}

fn select_phase_timer(state: &CarrierState, station: TimeStation) {
    *state.phase_frame.lock().unwrap() = None;
    LAST_PHASE_OUTPUT.store(u32::MAX, Ordering::Relaxed);
    unsafe {
        if !PHASE_TIMER_HANDLE.is_null() {
            esp_timer_stop(PHASE_TIMER_HANDLE);
            if station.phase_modulated() && PHASE_READY.load(Ordering::Relaxed) {
                // All PM profiles are sampled at 250 us; this avoids the
                // slow timer's tick drift during phase modulation.
                let rc = esp_timer_start_periodic(PHASE_TIMER_HANDLE, 250);
                if rc != 0 {
                    PHASE_READY.store(false, Ordering::Relaxed);
                    crate::web::log_diagnostic("[ERROR] [RF] phase timer start failed");
                }
            }
        }
    }
}


unsafe extern "C" fn on_tick_timer_callback(_arg: *mut core::ffi::c_void) {
    if let Some(ref state) = GLOBAL_STATE {
        if !state.is_transmitting.load(Ordering::Relaxed) {
            return;
        }

        let mut idx = state.current_tick_idx.load(Ordering::Relaxed);

        // Frame boundary check (at 1200 ticks = 60s)
        if idx >= TOTAL_FRAME_TICKS {
            let now_sec = unsafe { esp_idf_svc::sys::time(core::ptr::null_mut()) as u32 };

            // Carousel stage handoff check
            if state.carousel_enabled.load(Ordering::Relaxed) {
                let stage_start = state.stage_start_sec.load(Ordering::Relaxed);
                let stage_dur = state.stage_duration_sec.load(Ordering::Relaxed);
                if (now_sec.saturating_sub(stage_start)) >= stage_dur {
                    let stations = state.carousel_stations.lock().unwrap();
                    let current_stage = state.carousel_stage_idx.load(Ordering::Relaxed);
                    if current_stage + 1 < stations.len() {
                        let next_stage = current_stage + 1;
                        state.carousel_stage_idx.store(next_stage, Ordering::Relaxed);
                        state.stage_start_sec.store(now_sec, Ordering::Relaxed);

                        let next_st = stations[next_stage];
                        *state.active_station.lock().unwrap() = next_st;
                        let freq = next_st.carrier_freq_hz();
                        state.carrier_freq_hz.store(freq, Ordering::Relaxed);
                        setup_ledc_pwm(next_st);
                        select_phase_timer(state, next_st);
                    }
                }
            }

            // Regenerate frame for upcoming minute epoch (robust against +/- 1s boundary jitter)
            let station = *state.active_station.lock().unwrap();
            let mode = *state.active_time_mode.lock().unwrap();
            let offset = *state.active_gmt_offset_min.lock().unwrap();
            let frame_minute_sec = ((now_sec + 1) - ((now_sec + 1) % 60)) as u64;
            let (new_frame, _) = generate_frame_for_mode(station, frame_minute_sec, mode, offset, 0);

            *state.tick_buffer.lock().unwrap() = new_frame;
            idx = 0;
            state.current_tick_idx.store(0, Ordering::Relaxed);
        }

        let tick_val = {
            let buf = state.tick_buffer.lock().unwrap();
            get_tick_level(&*buf, idx)
        };

        state.current_tick_idx.store(idx + 1, Ordering::Relaxed);

        let station = *state.active_station.lock().unwrap();
        if station.phase_modulated() { return; }
        let duty = modulation_duty(station, tick_val);
        ledc_set_duty(ledc_mode_t_LEDC_LOW_SPEED_MODE, ledc_channel_t_LEDC_CHANNEL_0, duty);
        ledc_update_duty(ledc_mode_t_LEDC_LOW_SPEED_MODE, ledc_channel_t_LEDC_CHANNEL_0);
    }
}

// WWVB experiment: retain a weak carrier during reduced-amplitude symbols.
fn modulation_duty(station: TimeStation, high: bool) -> u32 {
    if weak_mode(station) { if high { 128 } else { 12 } } else if high { 1 } else { 0 }
}

fn weak_mode(station: TimeStation) -> bool { matches!(station, TimeStation::Wwvb) && WEAK_WWVB.load(Ordering::Relaxed) }

fn setup_ledc_pwm(station: TimeStation) {
    let freq_hz = station.carrier_freq_hz();
    let weak = weak_mode(station);
    let phase = station.phase_modulated();
    PHASE_READY.store(false, Ordering::Relaxed);
    unsafe {
        let timer_cfg = ledc_timer_config_t {
            speed_mode: ledc_mode_t_LEDC_LOW_SPEED_MODE,
            duty_resolution: if weak || phase { ledc_timer_bit_t_LEDC_TIMER_8_BIT } else { ledc_timer_bit_t_LEDC_TIMER_1_BIT },
            timer_num: ledc_timer_t_LEDC_TIMER_0,
            freq_hz,
            clk_cfg: 0,
            deconfigure: false,
        };
        let timer_rc = ledc_timer_config(&timer_cfg);
        let actual = ledc_get_freq(ledc_mode_t_LEDC_LOW_SPEED_MODE, ledc_timer_t_LEDC_TIMER_0);
        crate::web::log_diagnostic(&format!("[{}] [RF] target={} Hz actual={} Hz PWM={} bit rc={}", if timer_rc == 0 {"INFO"} else {"ERROR"}, freq_hz, actual, if weak || phase {8} else {1}, timer_rc));

        let ch_cfg = ledc_channel_config_t {
            gpio_num: PIN_ANTENNA,
            speed_mode: ledc_mode_t_LEDC_LOW_SPEED_MODE,
            channel: ledc_channel_t_LEDC_CHANNEL_0,
            intr_type: 0,
            timer_sel: ledc_timer_t_LEDC_TIMER_0,
            duty: 0, // Carrier OFF initially
            hpoint: 0,
            sleep_mode: 0,
            flags: Default::default(),
        };
        let channel_rc = ledc_channel_config(&ch_cfg);
        PHASE_READY.store(phase && timer_rc == 0 && channel_rc == 0, Ordering::Relaxed);
        if phase && !PHASE_READY.load(Ordering::Relaxed) {
            crate::web::log_diagnostic("[ERROR] [RF] phase PWM setup failed");
        }
    }
}

pub struct CarrierManager {
    pub state: Arc<CarrierState>,
}

impl CarrierManager {
    pub fn new(config: &AppConfig) -> Self {
        let state = Arc::new(CarrierState {
            is_transmitting: AtomicBool::new(false),
            active_station: Mutex::new(config.primary().station),
            carrier_freq_hz: AtomicU32::new(config.primary().station.carrier_freq_hz()),
            tick_buffer: Mutex::new([0u8; TIMEPROTO_MAX_LEVEL_BYTES]),
            current_tick_idx: AtomicUsize::new(0),
            phase_frame: Mutex::new(None),
            transmit_start_sec: AtomicU32::new(0),
            transmit_duration_sec: AtomicU32::new(0),
            active_slot_id: AtomicU8::new(config.primary().id),
            active_slot_name: Mutex::new(config.primary().name.clone()),
            active_time_mode: Mutex::new(config.primary().time_mode),
            active_gmt_offset_min: Mutex::new(config.primary().gmt_offset_min),
            trigger_source: Mutex::new("standby".to_string()),
            carousel_enabled: AtomicBool::new(false),
            carousel_stations: Mutex::new(Self::build_station_list(config.carousel_mask, config.primary().station)),
            carousel_stage_idx: AtomicUsize::new(0),
            stage_start_sec: AtomicU32::new(0),
            stage_duration_sec: AtomicU32::new(config.carousel_duration_min * 60),
        });

        unsafe {
            GLOBAL_STATE = Some(Arc::clone(&state));
            setup_ledc_pwm(config.primary().station);

            let timer_args = esp_timer_create_args_t {
                callback: Some(on_tick_timer_callback),
                arg: core::ptr::null_mut(),
                dispatch_method: esp_idf_svc::sys::esp_timer_dispatch_t_ESP_TIMER_TASK,
                name: b"50ms_tick\0".as_ptr() as *const _,
                skip_unhandled_events: true,
            };
            esp_timer_create(&timer_args, &raw mut TIMER_HANDLE);
            let phase_args = esp_timer_create_args_t {
                callback: Some(on_phase_timer_callback),
                arg: core::ptr::null_mut(),
                dispatch_method: esp_idf_svc::sys::esp_timer_dispatch_t_ESP_TIMER_TASK,
                name: b"phase_tick\0".as_ptr() as *const _,
                skip_unhandled_events: true,
            };
            esp_timer_create(&phase_args, &raw mut PHASE_TIMER_HANDLE);
        }

        CarrierManager { state }
    }

    pub fn build_station_list(mask: u16, fallback: TimeStation) -> Vec<TimeStation> {
        let mut list = Vec::new();
        for (i, &st) in ALL_STATIONS.iter().enumerate() {
            if (mask & (1 << i)) != 0 {
                list.push(st);
            }
        }
        if list.is_empty() {
            list.push(fallback);
        }
        list
    }

    pub fn start_slot(&self, config: &AppConfig, slot: &BroadcastSlot, duration_sec: Option<u32>, source: &str, carousel: bool) {
        if self.state.is_transmitting.load(Ordering::Relaxed) {
            return;
        }

        *self.state.trigger_source.lock().unwrap() = source.to_string();

        // Lock Wi-Fi modem sleep OFF during broadcast to ensure clean power rail
        unsafe {
            esp_idf_svc::sys::esp_wifi_set_ps(esp_idf_svc::sys::wifi_ps_type_t_WIFI_PS_NONE);
        }

        let now_sec = unsafe { esp_idf_svc::sys::time(core::ptr::null_mut()) as u32 };
        let is_carousel = carousel;

        let (first_station, total_duration, stage_dur) = if is_carousel {
            let stations = Self::build_station_list(config.carousel_mask, slot.station);
            let s_dur = config.carousel_duration_min * 60;
            let tot_dur = duration_sec.unwrap_or(stations.len() as u32 * s_dur);
            let first = stations[0];
            *self.state.carousel_stations.lock().unwrap() = stations;
            self.state.carousel_stage_idx.store(0, Ordering::Relaxed);
            self.state.stage_start_sec.store(now_sec, Ordering::Relaxed);
            self.state.stage_duration_sec.store(s_dur, Ordering::Relaxed);
            self.state.carousel_enabled.store(true, Ordering::Relaxed);
            (first, tot_dur, s_dur)
        } else {
            let tot_dur = duration_sec.unwrap_or(slot.broadcast_duration_min * 60);
            self.state.carousel_enabled.store(false, Ordering::Relaxed);
            *self.state.carousel_stations.lock().unwrap() = vec![slot.station];
            self.state.carousel_stage_idx.store(0, Ordering::Relaxed);
            self.state.stage_start_sec.store(now_sec, Ordering::Relaxed);
            self.state.stage_duration_sec.store(tot_dur, Ordering::Relaxed);
            (slot.station, tot_dur, tot_dur)
        };

        *self.state.active_station.lock().unwrap() = first_station;
        self.state.active_slot_id.store(slot.id, Ordering::Relaxed);
        *self.state.active_slot_name.lock().unwrap() = slot.name.clone();
        *self.state.active_time_mode.lock().unwrap() = slot.time_mode;
        *self.state.active_gmt_offset_min.lock().unwrap() = slot.gmt_offset_min;
        let freq = first_station.carrier_freq_hz();
        self.state.carrier_freq_hz.store(freq, Ordering::Relaxed);
        WEAK_WWVB.store(config.wwvb_weak_carrier, Ordering::Relaxed);
        setup_ledc_pwm(first_station);

        // Align initial frame and tick index precisely to wall-clock time
        let mut tv = esp_idf_svc::sys::timeval { tv_sec: 0, tv_usec: 0 };
        unsafe {
            esp_idf_svc::sys::gettimeofday(&mut tv, core::ptr::null_mut());
        }
        let delay_us = 50_000 - (tv.tv_usec % 50_000);
        if delay_us > 0 && delay_us < 50_000 {
            let target_us = unsafe { esp_idf_svc::sys::esp_timer_get_time() } + (delay_us as i64);
            while unsafe { esp_idf_svc::sys::esp_timer_get_time() } < target_us {}
        }

        // Re-read exact wall-clock time right at the 50ms boundary
        unsafe {
            esp_idf_svc::sys::gettimeofday(&mut tv, core::ptr::null_mut());
        }
        let clk_sec = tv.tv_sec as u32;
        let sec_in_min = (clk_sec % 60) as usize;
        let tick_in_sec = ((tv.tv_usec / 50_000) as usize).min(19);
        let now_tick_idx = sec_in_min * 20 + tick_in_sec;

        // Base the initial frame on the start of the current minute
        let minute_start_sec = (clk_sec - (clk_sec % 60)) as u64;
        let (frame, _) = generate_frame_for_mode(first_station, minute_start_sec, slot.time_mode, slot.gmt_offset_min, 0);
        let initial_tick_val = get_tick_level(&frame, now_tick_idx);
        *self.state.tick_buffer.lock().unwrap() = frame;
        self.state.transmit_start_sec.store(clk_sec, Ordering::Relaxed);
        self.state.transmit_duration_sec.store(total_duration, Ordering::Relaxed);

        // Immediately assert the current 50ms tick level and schedule next tick in 50ms
        self.state.current_tick_idx.store(now_tick_idx + 1, Ordering::Relaxed);
        self.state.is_transmitting.store(true, Ordering::SeqCst);

        select_phase_timer(&self.state, first_station);
        unsafe {
            if !first_station.phase_modulated() {
                let duty = modulation_duty(first_station, initial_tick_val);
                ledc_set_duty(ledc_mode_t_LEDC_LOW_SPEED_MODE, ledc_channel_t_LEDC_CHANNEL_0, duty);
                ledc_update_duty(ledc_mode_t_LEDC_LOW_SPEED_MODE, ledc_channel_t_LEDC_CHANNEL_0);
            }

            if !TIMER_HANDLE.is_null() {
                esp_timer_start_periodic(TIMER_HANDLE, 50_000); // 50,000 us = 50 ms
            }
        }
        crate::web::log_diagnostic(&format!("[INFO] [Carrier] Started {} ({} Hz, {}s)", first_station.station_name(), freq, total_duration));
        info!(
            "[Carrier] Broadcast started for {} ({} Hz, total {}s, stage {}s)",
            first_station.station_name(), freq, total_duration, stage_dur
        );
    }

    pub fn stop(&self, _modem_sleep_enabled: bool) {
        if !self.state.is_transmitting.load(Ordering::Relaxed) {
            return;
        }
        self.state.is_transmitting.store(false, Ordering::SeqCst);
        self.state.carousel_enabled.store(false, Ordering::Relaxed);
        *self.state.trigger_source.lock().unwrap() = "standby".to_string();

        unsafe {
            if !TIMER_HANDLE.is_null() {
                esp_timer_stop(TIMER_HANDLE);
            }
            if !PHASE_TIMER_HANDLE.is_null() { esp_timer_stop(PHASE_TIMER_HANDLE); }
            PHASE_READY.store(false, Ordering::Relaxed);
            let _phase_guard = PHASE_OUTPUT_LOCK.lock().unwrap();
            // Shut off carrier completely
            ledc_set_duty(ledc_mode_t_LEDC_LOW_SPEED_MODE, ledc_channel_t_LEDC_CHANNEL_0, 0);
            ledc_update_duty(ledc_mode_t_LEDC_LOW_SPEED_MODE, ledc_channel_t_LEDC_CHANNEL_0);

            // Apply configured Wi-Fi power saving mode when returning to standby
            let ps = esp_idf_svc::sys::wifi_ps_type_t_WIFI_PS_NONE;
            esp_idf_svc::sys::esp_wifi_set_ps(ps);
        }
        crate::web::log_diagnostic("[INFO] [Carrier] Broadcast stopped. Carrier OFF.");
        info!("[Carrier] Broadcast stopped. Carrier OFF.");
    }
}

