// SPDX-License-Identifier: GPL-3.0-only
//! Experimental phase-modulated LF civil time-code profiles.
//! References: ITU-R TF.583-4 Fig.4; ITU-R TF.2487-0 Figs.48–49;
//! NTP reference library TDF and documented ALS162 time-only bit allocation.
//! A phase sample is not an RF measurement or proof of receiver compatibility.

use crate::datetime::parse_timestamp;
use crate::protocols::{generate_frame_for_mode, get_tick_level, TimeMode, TimeStation};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RfSample {
    pub carrier: bool,
    /// Positive radians advance the carrier.
    pub phase_rad: f32,
}

#[derive(Clone, Debug)]
pub enum PhaseFrame {
    Oma([u8; 4]),
    Russian([[bool; 60]; 2]),
    Als162([bool; 60]),
}

fn sample(carrier: bool, phase_rad: f32) -> RfSample {
    RfSample { carrier, phase_rad }
}

impl PhaseFrame {
    /// Sample within a 60 s minute. ALS162 uses an origin 50 ms before
    /// UTC minute start so the first descending zero-crossing is on time.
    pub fn at(&self, elapsed_us: u32) -> RfSample {
        let sec = (elapsed_us / 1_000_000) as usize;
        if sec >= 60 { return sample(false, 0.0); }
        let us = elapsed_us % 1_000_000;
        match self {
            Self::Oma(markers) => {
                let off_until = if sec == 0 { 500_000 } else { 100_000 };
                let reversed = markers.contains(&(sec as u8))
                    && (150_000..250_000).contains(&us);
                sample(us >= off_until, if reversed { core::f32::consts::PI } else { 0.0 })
            }
            Self::Russian(bits) => {
                let slot = (us / 100_000) as usize;
                let local = us % 100_000;
                let one = match slot {
                    0 | 1 => bits[slot][sec],
                    7 | 8 => sec == 59,
                    9 => true,
                    _ => false,
                };
                if local >= 95_000 { return sample(false, 0.0); }
                if !(10_000..90_000).contains(&local) { return sample(true, 0.0); }
                let f = if one { 312.5 } else { 100.0 };
                let t = (local - 10_000) as f32 / 1_000_000.0;
                sample(true, 0.698 * (core::f32::consts::TAU * f * t).sin())
            }
            Self::Als162(bits) => {
                // Basic time code only: additional cyclic positioning code omitted.
                let count = if sec == 59 { 0 } else if bits[sec] { 2 } else { 1 };
                if us >= count * 100_000 { return sample(true, 0.0); }
                let t = (us % 100_000) as f32;
                let phi = if t < 25_000.0 { t / 25_000.0 }
                    else if t < 75_000.0 { 1.0 - (t - 25_000.0) / 25_000.0 }
                    else { -1.0 + (t - 75_000.0) / 25_000.0 };
                sample(true, phi)
            }
        }
    }
}

/// Historical OMA CET (fixed UTC+1) or specified local offset. Four phase
/// reversal positions encode the hour/minute of the upcoming minute.
pub fn oma_frame(epoch_sec: u64, offset_min: i32) -> PhaseFrame {
    let dt = parse_timestamp((epoch_sec as f64 + 60.0 + offset_min as f64 * 60.0) * 1000.0);
    let gaps = [dt.min % 10 + 1, dt.min / 10 + 1, dt.hour % 10 + 1, dt.hour / 10 + 1];
    let mut positions = [0; 4];
    let mut cursor = 60u8;
    for i in (0..4).rev() {
        cursor -= gaps[i];
        positions[i] = cursor;
    }
    PhaseFrame::Oma(positions)
}

fn bcd(value: u32) -> u32 {
    let mut raw = 0;
    let mut value = value;
    let mut shift = 0;
    while value != 0 {
        raw |= (value % 10) << shift;
        value /= 10;
        shift += 4;
    }
    raw
}

fn put_msb(bits: &mut [bool; 60], start: usize, width: usize, value: u32) {
    for i in 0..width { bits[start+i] = (value >> (width-1-i)) & 1 != 0; }
}
fn parity(bits: &[bool; 60], start: usize, end: usize) -> bool {
    bits[start..end].iter().fold(false, |p, b| p ^ *b)
}

/// RBU/RTZ: code of the upcoming minute; the documented Moscow time offset
/// is an integer hour. DUT1 uses the ITU unary code, dUT1 defaults to zero
/// (no independent offset feed). UTC MJD is truncated to four digits.
pub fn russian_frame(epoch_sec: u64, offset_hours: i32, dut1_ms: i16) -> PhaseFrame {
    let offset_hours = offset_hours.clamp(-12, 14);
    let epoch = epoch_sec + 60;
    let dt = parse_timestamp((epoch as f64 + offset_hours as f64 * 3600.0) * 1000.0);
    let mut a = [false; 60];
    let mut b = [false; 60];
    a[0] = true; b[0] = true;
    for i in 1..=8 {
        b[i] = dut1_ms >= (i as i16) * 100;
        b[i+8] = dut1_ms <= -(i as i16) * 100;
    }
    a[18] = offset_hours < 0;
    put_msb(&mut a, 19, 5, bcd(offset_hours.unsigned_abs()));
    put_msb(&mut a, 25, 8, bcd((dt.year % 100) as u32));
    put_msb(&mut a, 33, 5, bcd(dt.mon as u32));
    put_msb(&mut a, 38, 3, if dt.dow == 0 { 7 } else { dt.dow as u32 });
    put_msb(&mut a, 41, 6, bcd(dt.day as u32));
    put_msb(&mut a, 47, 6, bcd(dt.hour as u32));
    put_msb(&mut a, 53, 7, bcd(dt.min as u32));
    put_msb(&mut b, 18, 16, bcd(((epoch / 86400 + 40587) % 10000) as u32));
    b[49] = parity(&b, 18, 26);
    b[50] = parity(&b, 26, 34);
    b[53] = parity(&a, 18, 25);
    b[54] = parity(&a, 25, 33);
    b[55] = parity(&a, 33, 41);
    b[56] = parity(&a, 41, 47);
    b[57] = parity(&a, 47, 53);
    b[58] = parity(&a, 53, 60);
    PhaseFrame::Russian([a,b])
}

/// French ALS162 basic time code. Day-before/holiday inputs are explicit,
/// and leap-second flags are off (no authoritative live leap data).
pub fn als162_frame(epoch_sec: u64, mode: TimeMode, offset_min: i32,
                    day_before_holiday: bool, holiday: bool) -> PhaseFrame {
    let (am, _) = generate_frame_for_mode(TimeStation::Dcf77, epoch_sec, mode, offset_min, 0);
    let mut bits = [false;60];
    for sec in 15..59 {
        // DCF77 0 = 100 ms low, 1 = 200 ms low.
        bits[sec] = !get_tick_level(&am, sec*20+2);
    }
    bits[13] = day_before_holiday;
    bits[14] = holiday;
    bits[19] = false;
    let ones = bits[21..59].iter().filter(|&&b| b).count();
    for i in 0..4 { bits[3+i] = (ones >> (i+1)) & 1 != 0; }
    PhaseFrame::Als162(bits)
}

/// Station dispatch for the PM backend. For RBU/RTZ custom GMT is
/// truncated towards zero to an integer hour, as the profile encodes hours.
pub fn generate_phase_frame(station: TimeStation, epoch_sec: u64, mode: TimeMode,
                            offset_min: i32, dut1_ms: i16) -> Option<PhaseFrame> {
    let offset = if mode == TimeMode::Native { station.native_utc_offset_sec()/60 } else { offset_min };
    match station {
        TimeStation::Oma => Some(oma_frame(epoch_sec, offset)),
        TimeStation::Rbu | TimeStation::Rtz => Some(russian_frame(epoch_sec, offset/60, dut1_ms)),
        TimeStation::Als162 => Some(als162_frame(epoch_sec, mode, offset_min, false, false)),
        _ => None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn oma_itu_example() {
        // Use an arbitrary known hour independently of calendar date.
        let f = oma_frame(9*3600, 60);
        match &f { PhaseFrame::Oma(p) => assert_eq!(*p,[54,56,57,58]), _=>panic!() }
        assert!(!f.at(499_999).carrier);
        assert!(f.at(500_000).carrier);
        assert_eq!(f.at(54_149_999).phase_rad,0.0);
        assert_eq!(f.at(54_150_000).phase_rad,core::f32::consts::PI);
        assert_eq!(f.at(54_250_000).phase_rad,0.0);
    }

    #[test]
    fn russian_markers_and_parity() {
        let f = russian_frame(0,3,300);
        let PhaseFrame::Russian([a,b]) = &f else { panic!() };
        assert!(a[0] && b[0] && b[1] && b[2] && b[3] && !b[4]);
        assert_eq!(&a[19..24], &[false,false,false,true,true]);
        assert_eq!(&a[47..53], &[false,false,false,false,true,true]); // 03
        assert_eq!(&a[53..60], &[false,false,false,false,false,false,true]); // 01
        assert_eq!(b[58],parity(a,53,60));
        assert!(!f.at(95_000).carrier);
        assert!(f.at(94_999).carrier);
        assert!((f.at(10_800).phase_rad - 0.698).abs()<0.001);
        assert!((f.at(59_710_800).phase_rad - 0.698).abs()<0.001);
    }

    #[test]
    fn als_phase_and_checksum() {
        let f = als162_frame(1791289800,TimeMode::Native,0,true,false);
        let PhaseFrame::Als162(bits) = &f else { panic!() };
        assert!(bits[13] && !bits[14] && bits[20] && !bits[19]);
        let count = bits[21..59].iter().filter(|&&b| b).count();
        let decoded = (0..4).map(|i| if bits[3+i] { 1 << (i+1) } else { 0 }).sum::<usize>();
        assert_eq!(count,decoded);
        assert_eq!(f.at(25_000),sample(true,1.0));
        assert_eq!(f.at(50_000),sample(true,0.0));
        assert_eq!(f.at(75_000),sample(true,-1.0));
        assert_eq!(f.at(20_125_000),sample(true,1.0));
        assert_eq!(f.at(59_025_000),sample(true,0.0));
    }
}
