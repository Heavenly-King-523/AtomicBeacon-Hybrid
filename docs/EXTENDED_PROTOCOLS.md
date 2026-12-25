# Extended LF time code experiments / 擴充低頻時間碼實驗

The six original Multiband 6 channels keep their numeric IDs (0–5) and default
carousel selection. Additional stations are opt-in. No new watch compatibility
or hardware validation is claimed. Use short-range near-field coupling for
personal receiver testing; do not interfere with existing time broadcasts.

原有六頻代碼與預設循環選擇不變，新增七站可自行選取，並不代表
原有六局手錶可以接收，亦未完成實機收訊測試。不變更 PCB 或 Dual-OTA。

| ID | Station | Carrier | Profile |
|---:|---|---:|---|
| 6 | BSF (Taiwan draft / 台灣草案) | 77.5 kHz | Experimental time-only; public service payload zero, no warning flags |
| 7 | HBG (Switzerland historical / 瑞士歷史) | 75 kHz | ITU-R TF.583-5 Fig.17; parity positions reserved in this profile |
| 8 | JG2AS (Japan experimental / 日本歷史) | 40 kHz | Format A only; no historical Format B call sign |
| 9 | OMA (former Czechoslovakia / 捷克斯洛伐克歷史) | 50 kHz | ITU historical AM + PM hour and minute |
| 10 | RBU (Russia / 俄羅斯) | 66.666… kHz | ITU sinusoidal PM, Moscow time |
| 11 | RTZ (Russia / 俄羅斯) | 50 kHz | Same documented civil time-code layout as RBU |
| 12 | ALS162 (France / 法國) | 162 kHz | Basic time code, triangular PM |

BSF: [2010 BSMI report §2.11](https://www.bsmi.gov.tw/wSite/public/Attachment/f1299117330476.pdf#page=118),
[project overview](https://lfintaiwan.bitbucket.io/overview.html), and
[secondary bit allocation](https://en.wikipedia.org/wiki/BSF_(time_service)).
The BSMI report states that time refers to frame start; the exact field layout
is based on the secondary table because the primary graphic could not be
retrieved. This is an experimental draft, not an assertion of final BSF
compatibility; leap warnings and public-service information are not generated.

HBG: [ITU-R TF.583-5 Fig.17](https://www.itu.int/dms_pubrec/itu-r/rec/tf/R-REC-TF.583-5-200105-S!!PDF-E.pdf#page=22).
Minute/hour/noon/midnight marker variants cross-checked with
[OpenBSD radio clock paper](https://www.openbsd.org/papers/radio-clocks-asiabsdcon07.pdf).
Later HBG parity variants differ from this ITU profile.

JG2AS: [ITU-R TF.583-4 Fig.5](https://www.itu.int/dms_pubrec/itu-r/rec/tf/R-REC-TF.583-4-199706-S!!PDF-E.pdf#page=6).
The historical call-sign/special format B in minutes 15 and 45 is not implemented.

## Phase-modulation experiments / 相位調變實驗

The new Rust phase encoder provides an amplitude gate and phase in radians.
The experimental GPIO backend uses 8-bit LEDC with a 50% duty cycle, adjusting
HPOINT in a separate 250 µs software-timer callback. The original amplitude
modes keep the pre-existing 50 ms firmware path. The phase timer uses wall-clock
sampling, not a phase-locked RF reference. Timing jitter, PWM quantization,
actual carrier frequency and coupling must be measured before claiming
receiver compatibility. The existing 3.5 mH near-field circuit is not assumed
to work at 162 kHz. Start with short-range personal receiver tests only.

相位輸出屬實驗性功能，不是已校準的授時發射器。250 µs 軟體更新為取樣近似，
時序抖動、相位、實際頻率與現有工字電感在 162 kHz 的耦合均待示波器或 SDR
驗證。原有六頻接法與 Dual-OTA 保持不變。

- OMA: [ITU-R TF.583-4 Fig.4](https://www.itu.int/dms_pubrec/itu-r/rec/tf/R-REC-TF.583-4-199706-S!!PDF-E.pdf#page=5).
  Historical fixed CET (+1), upcoming hour/minute, no calendar date.
- RBU and RTZ: [ITU-R TF.2487-0 Figs.48–49](https://www.itu.int/dms_pub/itu-r/opb/rep/R-REP-TF.2487-2021-PDF-E.pdf#page=76)
  and [bit allocation cross-check](https://en.wikipedia.org/wiki/RBU_(radio_station)).
  The phase profile includes the binary-weighted BCD time fields, UTC truncated MJD,
  parity, unary DUT1 and 100/312.5 Hz sinusoidal PM.
  DUT1/dUT1 are zero in the firmware without a live corrections feed.
  Custom GMT is truncated toward zero to whole hours for these two stations.
  RBU is requested as 66,667 Hz (rounded from 200,000/3 Hz).
- ALS162: [SYRTE service](https://syrte.obspm.fr/spip/en/services/ref-temps/article/mise-a-disposition-du-temps-legal-par-le-signal-als162.html),
  [NTP TDF technical reference](https://www.ntp.org/reflib/tdf/) and
  [bit allocation](https://en.wikipedia.org/wiki/ALS162_time_signal).
  The basic time code includes the DCF-like calendar, parity, Hamming weight
  and triangular phase symbols centered on the UTC second. The extra cyclic
  positioning sequence, leap events and public holidays are not transmitted
  by this experimental firmware; holiday flags default to zero.
  The core encoder accepts explicit holiday flags.

## Other profiles checked / 其他已查核格式

- KRISS South Korean 65 kHz testbed: frequency publicly confirmed in
  [KRISS press release](https://www.kriss.re.kr/gallery.es?act=view&bid=0018&list_no=3173&mid=a10505000000);
  no verified complete bit allocation found. Not selectable.
- BPL 100 kHz: navigation/timing pulse service, not a verified complete
  minute calendar code; not selectable.
- DCF77 and WWVB additional PM profiles: separate from the existing AM
  profiles, not implemented in this branch.
- Beta VLF pulse timing lacks hour/date in the usual time marks, and is
  outside the LF calendar-code scope. Y3S, OLB5 and HLA use HF carriers
  (4.525, 3.17 and 5 MHz respectively), outside the LF scope.
