# Extended LF time code experiments / 擴充低頻時間碼實驗

The six original Multiband 6 channels keep their numeric IDs (0–5) and default
carousel selection. Additional stations are opt-in. No new watch compatibility
or hardware validation is claimed. Use short-range near-field coupling for
personal receiver testing; do not interfere with existing time broadcasts.

原有六頻代碼與預設循環選擇不變，新增三站可自行選取，並不代表
原有六局手錶可以接收，亦未完成實機收訊測試。不變更 PCB 或 Dual-OTA。

| ID | Station | Carrier | Profile |
|---:|---|---:|---|
| 6 | BSF (Taiwan draft / 台灣草案) | 77.5 kHz | Experimental time-only; public service payload zero, no warning flags |
| 7 | HBG (Switzerland historical / 瑞士歷史) | 75 kHz | ITU-R TF.583-5 Fig.17; parity positions reserved in this profile |
| 8 | JG2AS (Japan experimental / 日本歷史) | 40 kHz | Format A only; no historical Format B call sign |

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

Not selectable: OMA (phase reversal), RBU/RTZ (phase-modulated subcarrier),
ALS162 (continuous phase modulation), DCF77/WWVB PM variants, and BPL
(incomplete data). Their successful reproduction requires a finer waveform
engine and verification; binary amplitude gating is not equivalent.
