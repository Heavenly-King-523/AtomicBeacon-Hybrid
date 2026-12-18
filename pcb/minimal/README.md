# AtomicBeacon Minimal v1.0 / 極簡直插版

**45 × 30 mm, 2-layer, 1.6 mm, THT.** Based on the user's successful WWVB 8-bit weak-carrier synchronization using a direct GPIO drive, not the transistor LC circuit. This is a separate prototype PCB; the prior SMD and THT boards are unchanged.

依使用者已成功完成 WWVB 8-bit 弱載波對時的接法設計，無電晶體、無電容、無外接按鈕、無外接顯示器、無自繞線圈。其他協定未在此板實測；本 PCB 尚未實際打樣。

```
ESP32-C3 GPIO1 ── R1 220 Ω ── L1 3.5 mH ── GND
```

![Top assembly drawing](assembly_top.svg)

## Components / 物料

| Reference | Part | Specification |
|---|---|---|
| J1, J2 | Female socket × 2 | 1×8, 2.54 mm pitch, row spacing 15.24 mm |
| R1 | 220 Ω | 1/4 W axial, 10.16 mm formed lead pitch |
| L1 | 3.5 mH drum inductor | Ø16 × 18 mm, 12 mm lead spacing, 1.3 mm plated drill |
| Plug-in module | ESP32-C3 SuperMini | Existing module, USB-powered; not soldered by the PCB assembler |

H1/H2 are optional Ø2.2 mm unplated M2 mounting holes, not BOM components. USB points toward the board top. Verify the actual module pinout, header spacing, inductor body/lead dimensions and lead diameter before ordering. GPIO1 is J2 pin 7; GND is J2 pin 2. Other socket pins have no copper connection. No external power connection is needed.

## Manufacturing / 製板及代焊

- [Gerber + Excellon ZIP](AtomicBeacon_Minimal_Gerbers.zip): board-only manufacturing archive; 2-layer FR-4, 1.6 mm, standard 1 oz copper, HASL or ENIG.
- [BOM](AtomicBeacon_Minimal_Gerbers/bom.csv), [CPL](AtomicBeacon_Minimal_Gerbers/positions.csv), [individual pad coordinates](AtomicBeacon_Minimal_Gerbers/pad_positions.csv) are in the Gerber directory and supplied separately for THT assembly. CPL is top-side component centroid, mm, origin at bottom-left, positive Y upward, 0° nominal footprint rotation. Ask the assembler to confirm their convention and part sourcing; generic parts do not have verified manufacturer or LCSC numbers. The plug-in module is excluded.
- [PCB source](AtomicBeacon_Minimal.kicad_pcb), [schematic source](AtomicBeacon_Minimal.kicad_sch), [project](AtomicBeacon_Minimal.kicad_pro): open with KiCad 10, keeping the custom footprint directory and library tables alongside.
- [DRC](AtomicBeacon_Minimal-drc.rpt) and [ERC](AtomicBeacon_Minimal-erc.rpt): zero reported violations, zero unconnected pads, zero schematic parity differences. All twenty plated component drill coordinates match the pad table. These are design-file checks, not fabricated-board or RF compliance tests.

代焊廠只需焊接兩個母排針、電阻及電感；ESP32-C3 自行插上即可。工字電感可詢問自備料代焊，是否接受與費用由板廠確認。原版 SW1 接地提醒仍適用於原版，極簡版沒有 SW1。

## Electrical limitations / 電氣限制

This design intentionally preserves the tested direct-drive topology and 220 Ω resistor. It has no separate inductive transient clamp or driver; GPIO switching transients and current have not been measured, so electrical safety margins are not established. Do not bypass the resistor. Use only the intended 3.3 V GPIO, with USB supply to the ESP32 module. This board is for short-range personal watch synchronization; observe applicable RF rules.

直接驅動電感可能出現感應電壓尖峰，本版未加入獨立箝位保護，尚無示波器量測可確認 GPIO 電氣裕量。建議先小量打樣，不宣稱所有頻段或實體 PCB 已驗證。保留 220 Ω 串聯電阻且不得短接。

Hardware license: CERN-OHL-S-2.0, see repository LICENSE and hardware license.
