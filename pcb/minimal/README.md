# AtomicBeacon Minimal v1.0 / 極簡直插版

**45 × 30 mm, 2-layer, 1.6 mm, THT.** Based on the direct GPIO drive circuit that the user has successfully tested on every supported time-signal channel with a hand-wound antenna; WWVB 8-bit weak-carrier synchronization was also confirmed after replacing the antenna with a 3.5 mH drum inductor. This is a separate prototype PCB; the prior SMD and THT boards are unchanged.

極簡 GPIO 直接驅動接法已由使用者以自製線圈完成所有支援頻道的對時測試；將自製線圈替換為 3.5 mH 工字電感後，亦已成功完成 WWVB 8-bit 弱載波對時。無電晶體、無電容、無外接按鈕、無外接顯示器。標準 PCB 採用工字電感，實體 PCB 尚未打樣。

```
ESP32-C3 GPIO1 ── R1 220 Ω ── L1 3.5 mH ── GND
```

![Top assembly drawing](../diagrams/minimal-assembly-top.svg)

## Validation status / 測試完成狀態

| Configuration / 測試配置 | Result / 結果 |
|---|---|
| Direct GPIO + hand-wound antenna / GPIO 直驅＋自製線圈 | All supported channels tested successfully / 全部支援頻道對時測試完成 |
| Direct GPIO + 3.5 mH drum inductor / GPIO 直驅＋工字電感 | WWVB 8-bit weak-carrier synchronization confirmed / WWVB 8-bit 弱載波對時成功 |
| Minimal PCB v1.0 / 極簡實體 PCB | Layout checks passed; fabrication pending / 設計檢查通過，尚未打樣 |

The all-channel result refers to the user's existing breadboard tests; the inductor is an alternative antenna for the same circuit. / 全頻道測試結果來自使用者先前的麵包板實測，工字電感為相同線路的替換天線。

## Original author's Option B / 原作者 Option B

For the original direct-GPIO circuit with a DC-blocking capacitor and parallel LC tank, see the [Option B wiring SVG](../diagrams/option-b-breadboard.svg) and [assembly guide](../breadboard/README.md). This is a separate reference circuit, not the Minimal PCB wiring.

原作者的 Option B 另有隔直電容及並聯 LC 諧振電路，請見 [SVG 接線圖](../diagrams/option-b-breadboard.svg)。此為獨立參考接法，不影響極簡 PCB 及其測試紀錄。

## Standard solderless breadboard / 一般麵包板接法

![Minimal breadboard wiring — ESP32-C3, 220 Ω and interchangeable inductor or hand-wound loop](../diagrams/minimal-breadboard.svg)

[Full-size wiring diagram / 放大接線圖](../diagrams/minimal-breadboard.svg) · [Pin-by-pin instructions / 逐孔接線說明](BREADBOARD.md)

> [!IMPORTANT]
> **Close proximity is essential / 極簡接法請盡量貼近手錶**
>
> The direct GPIO drive is intended for very short-range magnetic coupling. Place the 3.5 mH drum inductor or hand-wound loop as close as possible to the watch, ideally with the insulated inductor/coil body directly touching the watch case. Rotate or move the watch to find the best reception orientation; avoid contacting exposed component leads or conductive PCB pads with a metal watch case or bracelet.
>
> 極簡接法為近距離磁場耦合，請讓工字電感或自製線圈與電波手錶的距離越近越好，最好直接將**絕緣的電感本體或線圈貼著手錶外殼**，並視接收狀況移動或旋轉手錶。金屬錶殼及錶帶不要接觸裸露的引腳或 PCB 焊盤。
>
> **Universal wiring / 通用接法：** Both the drum inductor and hand-wound antenna use the same GPIO1 → 220 Ω → antenna → GND circuit; use either one, not both in series or parallel. The wiring does not need to change when selecting another supported time station in firmware. All supported channels have been tested successfully using the hand-wound antenna. WWVB 8-bit has also been confirmed with the replacement drum inductor. Reception may vary with antenna placement and watch.
>
> 工字電感及自製線圈皆採同一接法，二選一即可。切換韌體支援的授時電台時不需重新接線，自製線圈已完成全部支援頻道對時測試，替換工字電感後也已確認 WWVB 8-bit 對時成功；接收效果仍可能因天線擺放及手錶而異。

## Components / 物料

| Reference | Part | Specification |
|---|---|---|
| J1, J2 | Female socket × 2 | 1×8, 2.54 mm pitch, row spacing 15.24 mm |
| R1 | 220 Ω | 1/4 W axial, 10.16 mm formed lead pitch |
| L1 | 1618 / 352 — 3.5 mH drum inductor | Ø16 × 18 mm, 12 mm lead spacing, 1.3 mm plated drill |
| Plug-in module | ESP32-C3 SuperMini | Existing module, USB-powered; not soldered by the PCB assembler |

**L1 sourcing / 工字電感選購料號與搜尋關鍵字：** `1618 3.5mH (3500µH / 352)` — two-lead radial open drum-core (I-type) inductor. 1618 refers to the 16 × 18 mm body size; 352 is the three-digit inductance code (35 × 10² µH). These are generic size/value identifiers, not a verified manufacturer-specific MPN or LCSC code. The [upstream hardware description](https://github.com/thomaslr/MultiBand6-ESP32-AtomicBeacon#hardware) specifies this size and inductance but does not identify the manufacturer. Confirm 12 mm lead spacing and fit with the supplier before ordering.

搜尋：`1618 3.5mH 工字電感`、`16x18 3500uH 工字型電感`、`1618 352 I-type drum core inductor`。選擇兩腳直插、開放式工字磁芯；1618 是尺寸規格，352 是電感值代碼，並非已核實的品牌專屬料號。購買前確認腳距約 12 mm，勿誤買 3.5 µH、350 µH 或共模電感。

H1/H2 are optional Ø2.2 mm unplated M2 mounting holes, not BOM components. USB points toward the board top. Verify the actual module pinout, header spacing, inductor body/lead dimensions and lead diameter before ordering. GPIO1 is J2 pin 7; GND is J2 pin 2. Other socket pins have no copper connection. No external power connection is needed.

## Manufacturing / 製板及代焊

- [Gerber + Excellon ZIP](AtomicBeacon_Minimal_Gerbers.zip): board-only manufacturing archive; 2-layer FR-4, 1.6 mm, standard 1 oz copper, HASL or ENIG.
- [BOM](AtomicBeacon_Minimal_Gerbers/bom.csv), [CPL](AtomicBeacon_Minimal_Gerbers/positions.csv), [individual pad coordinates](AtomicBeacon_Minimal_Gerbers/pad_positions.csv) are in the Gerber directory and supplied separately for THT assembly. CPL is top-side component centroid, mm, origin at bottom-left, positive Y upward, 0° nominal footprint rotation. Ask the assembler to confirm their convention and part sourcing; generic parts do not have verified manufacturer or LCSC numbers. The plug-in module is excluded.
- [PCB source](AtomicBeacon_Minimal.kicad_pcb), [schematic source](AtomicBeacon_Minimal.kicad_sch), [project](AtomicBeacon_Minimal.kicad_pro): open with KiCad 10, keeping the custom footprint directory and library tables alongside.
- [DRC](AtomicBeacon_Minimal-drc.rpt) and [ERC](AtomicBeacon_Minimal-erc.rpt): zero reported violations, zero unconnected pads, zero schematic parity differences. All twenty plated component drill coordinates match the pad table. These are design-file checks, not fabricated-board or RF compliance tests.

代焊廠只需焊接兩個母排針、電阻及電感；ESP32-C3 自行插上即可。工字電感可詢問自備料代焊，是否接受與費用由板廠確認。原版 SW1 接地提醒仍適用於原版，極簡版沒有 SW1。

## Electrical limitations / 電氣限制

This design intentionally preserves the tested direct-drive topology and 220 Ω resistor. It has no separate inductive transient clamp or driver; GPIO switching transients and current have not been measured, so electrical safety margins are not established. Do not bypass the resistor. Use only the intended 3.3 V GPIO, with USB supply to the ESP32 module. This board is for short-range personal watch synchronization; observe applicable RF rules.

直接驅動電感可能出現感應電壓尖峰，本版未加入獨立箝位保護，尚無示波器量測可確認 GPIO 電氣裕量。建議先小量打樣；全頻道對時已於自製線圈麵包板接法完成測試，尚非實體 PCB 的驗證結果。保留 220 Ω 串聯電阻且不得短接。

Hardware license: CERN-OHL-S-2.0, see repository LICENSE and hardware license.
