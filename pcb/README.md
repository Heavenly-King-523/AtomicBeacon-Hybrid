# MultiBand 6 ESP32 Atomic Beacon — Hardware & PCB Designs

This directory contains three printed circuit board designs for the **MultiBand 6 ESP32 Atomic Clock Beacon**, optimized for different fabrication and assembly workflows.

The original SMD and THT boards integrate the RF switching driver, flyback diode protection, resonant LC tank, bulk/RF power decoupling, tactile manual sync pushbutton, $I^2C$ OLED display header, and dual antenna connections (onboard $16\times 18\text{ mm}$ drum inductor + screw terminal block).


**New: [Minimal direct GPIO THT board / 極簡直插版](minimal/)** — 45 × 30 mm; GPIO1 → 220 Ω → 3.5 mH → GND. Based on the user's successful all-channel tests with a hand-wound antenna and WWVB 8-bit synchronization with the replacement drum inductor; PCB fabrication pending. No transistor, LC tuning capacitor or SW1. [Gerber ZIP](minimal/AtomicBeacon_Minimal_Gerbers.zip); BOM and CPL are in its Gerber directory.

> [!WARNING]
> **Known SW1 ground issue / 已知 SW1 按鈕接地問題**
>
> The upstream author reported that the manual-sync button on a fabricated PCB may lack a reliable GND connection. The affected board revision (THT or SMD) was not specified; this is a precaution for both versions, not a confirmed defect in both. Before applying power, check continuity from the SW1 GND pads to a verified board GND (e.g. the ESP32 GND pin). If continuity is absent, ask the assembler to connect the SW1 ground pad to a verified GND point with an insulated jumper. Do not connect the GPIO3/signal pads directly to GND permanently. Alternatively, leave SW1 unused and use the ESP32 BOOT button for manual sync if the installed firmware supports it; do not hold BOOT during power-up unless entering the bootloader is intended.
>
> 原作者曾回報實際製作的 PCB 上，手動授時按鈕可能沒有可靠的 GND 接地。回報未指明受影響的板本（THT 或 SMD），因此兩種版本均提醒檢查，並非已確認兩者都有缺陷。請在斷電時，量測 SW1 的 GND 焊盤與已確認的板上 GND（例如 ESP32 的 GND 腳位）是否導通；若不導通，請代焊廠用絕緣跳線將 SW1 接地端接至可靠 GND，勿將 GPIO3 訊號端永久短接到地。也可不使用 SW1，改用韌體支援的 ESP32 BOOT 按鈕手動授時；除非要進入燒錄模式，否則不要在上電時按住 BOOT。
>
> **Documentation notice only / 僅補充提醒：** PCB layout, schematic, Gerber, BOM and CPL remain unchanged. This is not a verified hardware fix.


---

**[Upstream Option B / 原作者 Option B](diagrams/option-b-breadboard.svg)** — direct GPIO with series DC-blocking capacitor, 220 Ω resistor and parallel LC tank; [breadboard wiring guide](breadboard/README.md). Separate from the tested Minimal design.

**[All wiring and assembly diagrams / 全部接線與組裝圖](diagrams/README.md)** — SVG illustrations and interactive Option A HTML, including both localized hand-wound coil diagrams.

## 🧭 Hardware Design Comparison

| Specification | SMT Carrier Board ([`smd/`](smd/)) | Through-Hole DIY ([`hole-through/`](hole-through/)) | Solderless Breadboard ([`breadboard/`](breadboard/)) |
| :--- | :--- | :--- | :--- |
| **Target User** | Automated Turnkey Assembly via JLCPCB | 100% Hand-Solderable DIY Makers | Rapid Prototyping & Testing |
| **Dimensions** | **$58.0\text{ mm} \times 36.0\text{ mm}$** ($2.28" \times 1.42"$) | **$70.0\text{ mm} \times 46.0\text{ mm}$** ($2.76" \times 1.81"$) | Standard Half / Full Breadboard |
| **Component Tech** | SMD 0805, SOT-23, SOD-123 | **100% Through-Hole passives** | Standard Lead Passives & Jumpers |
| **RF Transistor ($Q_1$)** | SOT-23 MMBT2222A / C1815 | **TO-92** C1815 or 2N2222 (with explicit `E, C, B` silk) | **TO-92** C1815 or 2N2222 |
| **Flyback Diode ($D_1$)** | SOD-123 1N5819HW | **DO-41 Axial** 1N5819 (or 1N4148 / 1N4007) | Optional / Built-in clamp |
| **Resistors ($R_1$–$R_6$)** | 0805 SMD resistors | **1/4W Axial DIN0207** ($10.16\text{ mm}$ / $400\text{ mil}$ pitch) | 1/4W Axial Through-Hole |
| **Decoupling ($C_3, C_4$)** | 0805 SMD ceramic ($10\,\mu\text{F}, 100\text{ nF}$) | **Radial Electrolytic** ($10\,\mu\text{F}$) + **Radial Ceramic** ($100\text{ nF}$) | Breadboard rail decoupling |
| **Tank Tuning ($C_1, C_2$)** | 0805 base + 5.08 mm THT socket | **Dual 5.08 mm Box Film / Radial sockets** | 1.5 nF Film across Rows 12–16 |
| **MCU Socket ($U_1$)** | $2\times 1\times 8$ Female Header ($2.54\text{ mm}$) | **$2\times 1\times 8$ Female Header** ($2.54\text{ mm}$, $600\text{ mil}$ row spacing) | Direct socket across center ravine |
| **Antenna Coil ($L_1$)** | $16\times 18\text{ mm}$ 3.5 mH Drum Inductor | **$16\times 18\text{ mm}$ 3.5 mH Drum Inductor** ($12.0\text{ mm}$ pitch) | $16\times 18\text{ mm}$ 3.5 mH Drum Inductor |
| **Assembly Cost** | **$0.00 setup fees** (100% JLCPCB Basic parts) | **$0.00 assembly** (assemble with hand soldering iron) | **$0.00** (Zero soldering required) |
| **DRC Validation** | **0 errors, 0 warnings, 0 unconnected** | **0 errors, 0 warnings, 0 unconnected** | N/A (Plug-and-play wiring) |

---

## 📌 Pin Assignments & Boot-Safe Architecture

The original two designs route the RF carrier output to **GPIO 1** to guarantee 100% boot and flashing reliability:

| Board Pin | Signal / Function | Circuit Role | Boot / Strapping Safety |
| :--- | :--- | :--- | :--- |
| **GPIO 1** | **RF Carrier Out** | Drives base of $Q_1$ via $1\text{ k}\Omega$ ($R_1$) | **100% Boot-Safe.** Pure GPIO/ADC on ESP32-C3 with zero strapping functions. Allows flashing over USB while assembled. |
| **GPIO 2** | *Unconnected* | *(Reserved)* | Avoided for RF driving because GPIO 2 is an ESP32-C3 strapping pin that prevents USB/serial download mode if pulled low. |
| **GPIO 3** | **Manual Sync** | Tactile button $SW_1$ + header $J_3$ | Safe. $10\text{ k}\Omega$ pull-up ($R_6$) to $+3.3\text{V}$, active LOW. |
| **GPIO 4** | **I2C SDA** | Display / Sensor Header $J_2$ | Safe. $4.7\text{ k}\Omega$ pull-up ($R_4$) to $+3.3\text{V}$. |
| **GPIO 5** | **I2C SCL** | Display / Sensor Header $J_2$ | Safe. $4.7\text{ k}\Omega$ pull-up ($R_5$) to $+3.3\text{V}$. |
| **GPIO 8** | **Status LED** | Onboard ESP32-C3 blue LED | Calm breathing pulse during broadcast; dark in standby. |
| **GPIO 9** | **BOOT Button** | Onboard ESP32-C3 tactile switch | Internal pull-up to $+3.3\text{V}$. |

---

## 📁 Directory Structure

```
pcb/
├── minimal/                        # Minimal GPIO-direct THT (45×30 mm)
│   ├── AtomicBeacon_Minimal.kicad_pro / .kicad_pcb / .kicad_sch
│   ├── AtomicBeacon_Minimal_Gerbers.zip
│   ├── AtomicBeacon_Minimal_Gerbers/ # Gerbers, drills, BOM, CPL, pad positions
│   └── README.md
├── smd/                            # SMT Turnkey Carrier Board (58×36 mm)
│   ├── MultiBand6_Beacon.kicad_pro
│   ├── MultiBand6_Beacon.kicad_sch
│   ├── MultiBand6_Beacon.kicad_pcb
│   ├── MultiBand6_Beacon-drc.rpt       # Clean DRC report (0 violations)
│   ├── make_pcb.py                     # Python generator script
│   ├── MultiBand6_Beacon_Top.png
│   ├── MultiBand6_Beacon_3D_Isometric.png
│   ├── README.md                       # SMT ordering & assembly guide
│   └── MultiBand6_Beacon_Gerbers/
│       ├── (Gerber and drill files)
│       ├── bom.csv                     # BOM
│       └── positions.csv               # CPL
│
├── hole-through/                   # 100% Through-Hole DIY Board (70×46 mm)
│   ├── MultiBand6_Beacon_THT.kicad_pro
│   ├── MultiBand6_Beacon_THT.kicad_sch
│   ├── MultiBand6_Beacon_THT.kicad_pcb
│   ├── MultiBand6_Beacon_THT_Gerbers.zip # JLCPCB manufacturing archive
│   ├── MultiBand6_Beacon_THT-drc.rpt     # Clean DRC report (0 violations)
│   ├── make_pcb.py                       # Python generator script
│   ├── MultiBand6_Beacon_THT_Top.png
│   ├── MultiBand6_Beacon_THT_3D_Isometric.png
│   ├── README.md                         # DIY build guide
│   ├── PCBA.md                           # Assembly guide
│   └── MultiBand6_Beacon_THT_Gerbers/
│       ├── (Gerber and drill files)
│       ├── bom.csv
│       ├── bom_pcba.csv
│       ├── positions.csv
│       ├── pad_positions.csv
│       └── positions_kicad.csv
│
├── diagrams/                       # All hardware SVG and interactive diagrams
│   ├── option-a-breadboard.svg / .html
│   ├── option-b-breadboard.svg
│   ├── minimal-breadboard.svg
│   ├── minimal-assembly-top.svg
│   ├── tht-assembly-top.svg
│   ├── hand-wound-coil-en.svg / hand-wound-coil-zh-TW.svg
│   └── README.md
└── breadboard/                     # Solderless Breadboard Prototyping Layout
    └── README.md                         # Breadboard wiring guide & row mapping
```

---

## 🚀 Quick Getting Started Guide

1. **For Turnkey Assembled Boards:**
   * Go to [`pcb/smd/`](smd/).
   * ZIP the Gerber and drill files (excluding CSVs) in [`smd/MultiBand6_Beacon_Gerbers/`](smd/MultiBand6_Beacon_Gerbers/), then upload the ZIP to [JLCPCB](https://jlcpcb.com/).
   * Enable **PCB Assembly** and upload [`bom.csv`](smd/MultiBand6_Beacon_Gerbers/bom.csv) and [`positions.csv`](smd/MultiBand6_Beacon_Gerbers/positions.csv) separately.
   * All 11 SMD parts (including the tactile sync button) incur **$0.00 setup fees** (100% Basic Parts).
2. **For Hand-Soldered DIY Boards:**
   * Go to [`pcb/hole-through/`](hole-through/).
   * Upload `MultiBand6_Beacon_THT_Gerbers.zip` to [JLCPCB](https://jlcpcb.com/).
   * Select 2-layer, 1.6 mm thickness, HASL finish. No SMT assembly needed.
   * Hand solder using standard axial passives, TO-92 transistor, and M3 hardware, or use the [THT PCBA instructions](hole-through/PCBA.md) for outsourced assembly.
3. **For Solderless Breadboard Prototyping:**
   * Go to [`pcb/breadboard/`](breadboard/).
   * Open [`option-a-breadboard.html`](diagrams/option-a-breadboard.html) in your browser.
   * Follow the step-by-step row mapping to wire up the circuit in under 5 minutes without soldering.

---

## 📜 Hardware License & Commercial Terms

All hardware design files — schematics, PCB layouts, generator scripts (`make_pcb.py`), Gerbers/drills, BOMs, centroid files, and breadboard documentation in this directory — are licensed under the **[CERN Open Hardware Licence Version 2 - Strongly Reciprocal (CERN-OHL-S v2)](../LICENSES/CERN-OHL-S-v2.txt)** (`CERN-OHL-S-2.0`).

* **Open Hardware Permissions:** Anyone may inspect, modify, manufacture, assemble, and distribute boards (for personal, educational, or commercial use) in accordance with the CERN-OHL-S v2.
* **Reciprocal Copyleft:** If you convey or distribute manufactured boards or modified hardware designs, you must make the Complete Source (schematics, PCB layouts, scripts, BOMs) publicly available under the CERN-OHL-S v2.
* **Commercial License Available:** If your organization wishes to manufacture or sell pre-assembled devices under proprietary/closed-source terms without CERN-OHL-S v2 source-disclosure obligations, a separate commercial license is available directly from the copyright holder ([@thomaslr](https://github.com/thomaslr)). See [`LICENSE`](../LICENSE) for full details.
