# MultiBand 6 ESP32 Atomic Beacon — Solderless Breadboard Prototyping

This directory contains the visual layout and wiring documentation for building the **MultiBand 6 ESP32 Atomic Clock Beacon** on a standard solderless breadboard.

> **Simpler alternative / 極簡接法：** See the [direct GPIO breadboard layout](../minimal/BREADBOARD.md) for the resistor + interchangeable coil design.

---

## 🎨 Visual Diagram & Interactive Preview

* **Interactive HTML Preview:** Open [`option-a-breadboard.html`](../diagrams/option-a-breadboard.html) in any web browser.
* **Vector Graphic (SVG):** View [`option-a-breadboard.svg`](../diagrams/option-a-breadboard.svg) directly in GitHub, VS Code, or an image viewer.

---

## Option B — Direct GPIO + LC tank / 原作者 Option B 直驅諧振接法

![Option B schematic and breadboard wiring](../diagrams/option-b-breadboard.svg)

[View full-size SVG / 放大接線圖](../diagrams/option-b-breadboard.svg) · [Original author’s Option B / 原作者線路](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon#option-b-direct-gpio-drive-minimalist-bench--desk-use)

```
GPIO1 ── Cblock 1 µF ── Rdamp 220 Ω ──┬── L1 3.5 mH ──┬── GND
                                    └── C1 1.5 nF ──┘
```

| Component / 元件 | Specification / 規格 | Breadboard holes / 孔位 |
|---|---|---|
| ESP32-C3 SuperMini | USB-powered; GPIO1 F7, GND F2 | B1–B8 / F1–F8 |
| Cblock | 1 µF or 100 nF, non-polar / 無極性隔直電容 | H7 → H10 |
| Rdamp | 220 Ω, 1/4 W | I10 → I14 |
| L1 | 3.5 mH / 3500 µH (352), 16 × 18 mm (1618), I-type drum core / 工字電感 | J14 → J19 |
| C1 | 1.5 nF (1500 pF, 152), film or C0G/NP0, ≥50 V / 薄膜或陶瓷電容 | F14 → F19 |
| GND jumper / 接地跳線 | Insulated wire / 絕緣導線 | G2 → G19 |

All connections within a given F–J strip are electrically common. The diagram uses separate holes to avoid crowding. Shape the leads gently or use insulated extensions if the actual lead spacing does not match. The parallel LC tank has a nominal resonance of approximately 69.46 kHz. The series capacitor blocks DC, but is not a dedicated voltage-transient clamp.

同一排 F–J 孔位內部相通，圖中電感與電容為**並聯**，隔直電容和 220 Ω 電阻為**串聯**。腳距不同時請使用絕緣延長線，不要將多個引腳硬塞進同一孔。只透過 USB 供電，不接 5 V 電源軌。此接法名目諧振頻率約 69.46 kHz，隔直電容不等同獨立突波箝位保護。建議將絕緣的電感本體貼近手錶。

**Validation / 測試狀態：** This is the upstream reference Option B, not the user's verified two-component Minimal circuit. It is supplied as a separate wiring reference; no all-channel test result is claimed for Option B. / 此為原作者 Option B 參考接法，與已完成全頻道測試的極簡接法不同，不共用實測紀錄。

---

## 📌 Circuit Overview & Boot-Safe Pinout

* **MCU:** ESP32-C3 SuperMini mounted across the center ravine (Rows 1 to 8).
* **RF Output:** **GPIO 1** (Pin F7 on ESP32-C3 SuperMini) $\rightarrow$ 100% boot-safe and flash-safe.
* **Switching Transistor ($Q_1$):** 2SC1815 (JIS pinout: Emitter-Collector-Base) or 2N2222 (E-B-C pinout with swapped Base/Collector).
* **LC Tank ($L_1, C_1$):** 16×18 mm 3.5 mH drum core inductor in parallel with 1.5 nF capacitor across Rows 12 and 16.
* **Base Resistor ($R_1$):** $1\text{ k}\Omega$ spanning directly from Row 7 (GPIO 1) to Row 11 (C1815 Base).
* **Damping Resistor ($R_2$):** $220\,\Omega$ connected from Row 16 (LC Tank high side) to the (+) 5V power rail.
* **Bedside Manual Sync Button ($SW_1$):** Momentary tactile pushbutton connected from Row 5 (GPIO 3 / Pin F5) to the (-) Ground Rail.
* **Sync Pull-Up Resistor ($R_6$):** $10\text{ k}\Omega$ connected from Row 5 (GPIO 3) to Row 3 (3V3 rail / Pin F3).
* **I2C Expansion ($J_2$, Optional):** $0.96"$ OLED display connected to Row 2 (GND), Row 3 (3V3), Row A1 (GPIO 5 / SCL), and Row F4 (GPIO 4 / SDA) with $4.7\text{ k}\Omega$ pull-ups ($R_4, R_5$) to 3.3V.

---

## 📋 Row Mapping Table (C1815 NPN + Sync Button)

```
  (+) POWER RAIL  [+5V from ESP32 Pin F1]  ─── (Red Line)
  (-) GROUND RAIL [GND from ESP32 Pin F2]  ─── (Blue Line)

   Row    [A B C D E]  (Center Ravine)  [F G H I J]
  ────────────────────────────────────────────────────────────────────────
   01:    [ . . . . . ] ── [ESP32-C3] ── [ 5V ]  [ . . . . ] ── Wire to (+) 5V Rail
   02:    [ . . . . . ] ── [SuperMini]── [ GND ] [ . . . . ] ── Wire to (-) GND Rail
   03:    [ . . . . . ] ── [ Rows   ] ── [ 3V3 ] [ . . . . ] ── [ 10k R6 Pull-Up ]
   04:    [ . . . . . ] ── [ 1 to 8 ] ── [ IO4 ] [ . . . . ]          │
   05:    [ . . . . . ] ── [ across ] ── [ IO3 ] [ . . . . ] ◄────────┘ (GPIO 3 Sync)
          [ SW1 Push  ] ── [ ravine ] ── [ Button]           ── Momentary Pushbutton to (-) GND
   06:    [ . . . . . ] ── [        ] ── [ IO2 ] [ . . . . ]
   07:    [ . . . . . ] ── [        ] ── [ IO1 ] [ . . . . ] ── [ 1k R_base ]
   08:    [ . . . . . ] ── [        ] ── [ IO0 ] [ . . . . ]          │
                                                                      │
   11:    [ . . . . . ]                  [ . . . . . ] ── C1815 BASE (B, Pin 3) ◄─┘ (Closest to IO1!)
   12:    [ . . . . . ]                  [ . . . . . ] ── C1815 COLLECTOR (C, Pin 2)
                                               │
                                       ┌───────┴───────────────┐
                                       │ 16x18 3.5mH I-Type Ind│  (Parallel LC Tank: Rows 12–16)
                                       │ 1.5nF Capacitor       │  (Col F: Cap, Col H: Inductor)
                                       └───────┬───────────────┘
                                               │
   13:    [ . . . . . ]                  [ . . . . . ] ── C1815 EMITTER (E, Pin 1) ── Wire to (-) Blue GND
   ...
   16:    [ . . . . . ]                  [ . . . . . ] ── LC Tank High Side
                                               │
                                         [ 220 ohm ]   ── R_damp connects directly
                                               │          from Row 16 to (+) 5V Rail
  ────────────────────────────────────────────────────────────────────────
```

> [!WARNING]
> **Transistor Pinout Warning:** The Japanese JIS pinout for the 2SC1815 is **Emitter (1), Collector (2), Base (3)** facing the flat side with leads pointing down. If you substitute a western 2N2222 / PN2222 (which has an **Emitter (1), Base (2), Collector (3)** pinout), you must route the $1\text{ k}\Omega$ base resistor to the middle pin (Base) and the LC tank to the right pin (Collector).

---

## 📜 Hardware License

Licensed under the **[CERN Open Hardware Licence Version 2 - Strongly Reciprocal (CERN-OHL-S v2)](../../LICENSES/CERN-OHL-S-v2.txt)** (`CERN-OHL-S-2.0`). **Commercial License Available** for proprietary/closed-source manufacturing — see [`LICENSE`](../../LICENSE).
