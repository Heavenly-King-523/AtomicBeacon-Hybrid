# THT 客供料／代焊資料 · Through-hole assembly package

本套件依此目錄既有 70 × 46 mm PCB 產生。PCB、線路、Gerber 與鑽孔內容均未修改。適用於人工插件／波峰焊詢價；不是未經確認即可上線的自動插裝程式。

This package is derived from the existing 70 × 46 mm board. The PCB layout, circuit and manufacturing layer/drill contents are unchanged. Intended for manual insertion / wave soldering quotations, not unattended automatic placement without a vendor review.


> [!WARNING]
> **Known SW1 ground issue / 已知 SW1 按鈕接地問題**
>
> The upstream author reported that the manual-sync button on a fabricated PCB may lack a reliable GND connection. The affected board revision (THT or SMD) was not specified; this is a precaution for both versions, not a confirmed defect in both. Before applying power, check continuity from the SW1 GND pads to a verified board GND (e.g. the ESP32 GND pin). If continuity is absent, ask the assembler to connect the SW1 ground pad to a verified GND point with an insulated jumper. Do not connect the GPIO3/signal pads directly to GND permanently. Alternatively, leave SW1 unused and use the ESP32 BOOT button for manual sync if the installed firmware supports it; do not hold BOOT during power-up unless entering the bootloader is intended.
>
> 原作者曾回報實際製作的 PCB 上，手動授時按鈕可能沒有可靠的 GND 接地。回報未指明受影響的板本（THT 或 SMD），因此兩種版本均提醒檢查，並非已確認兩者都有缺陷。請在斷電時，量測 SW1 的 GND 焊盤與已確認的板上 GND（例如 ESP32 的 GND 腳位）是否導通；若不導通，請代焊廠用絕緣跳線將 SW1 接地端接至可靠 GND，勿將 GPIO3 訊號端永久短接到地。也可不使用 SW1，改用韌體支援的 ESP32 BOOT 按鈕手動授時；除非要進入燒錄模式，否則不要在上電時按住 BOOT。
>
> **Documentation notice only / 僅補充提醒：** PCB layout, schematic, Gerber, BOM and CPL remain unchanged. This is not a verified hardware fix.


## 檔案 / Files

BOM 與座標表集中在 Gerber 資料夾中；製板請使用純 Gerber/鑽孔 ZIP，代焊 CSV 另行上傳。 / Assembly CSVs are grouped inside the Gerber directory; use the fabrication-only ZIP for PCB production and upload assembly CSVs separately.

| File | Purpose / 用途 |
| --- | --- |
| [MultiBand6_Beacon_THT_Gerbers.zip](MultiBand6_Beacon_THT_Gerbers.zip) | PCB fabrication ZIP; 12 original Gerber/drill/job files, byte-for-byte unchanged / 原始生產檔 |
| [bom_pcba.csv](MultiBand6_Beacon_THT_Gerbers/bom_pcba.csv) | Assembly BOM, 17 physical parts per board / 代焊用 BOM，每片 17 件 |
| [positions.csv](MultiBand6_Beacon_THT_Gerbers/positions.csv) | Matching assembly CPL, mm, top side, 17 positions / 代焊座標 |
| [tht-assembly-top.svg](../diagrams/tht-assembly-top.svg) | Top-side orientation map / 正面組裝與極性圖 |
| [pad_positions.csv](MultiBand6_Beacon_THT_Gerbers/pad_positions.csv) | Exact original PCB pad coordinates and nets, including C2 / 原 PCB 孔位與網路 |
| [positions_kicad.csv](MultiBand6_Beacon_THT_Gerbers/positions_kicad.csv) | Raw KiCad 10.0.8 placement export, for traceability only / KiCad 原始匯出，非下單檔 |
| [bom.csv](MultiBand6_Beacon_THT_Gerbers/bom.csv) | Original descriptive BOM / 保留原始物料表 |

## 下單與供料 / Ordering and sourcing

1. Upload the Gerber ZIP for bare PCB fabrication (FR-4, 2 layers, 70 × 46 mm, 1.6 mm nominal thickness). / 上傳 Gerber ZIP 進行 PCB 製造。
2. If ordering assembly, upload **bom_pcba.csv** and **positions.csv**. Also send the top assembly map and pad list to the assembler; ask for manual THT insertion/wave soldering. / 委託代焊時一併提供 BOM、CPL、組裝圖與孔位表，要求人工插件或波峰焊。
3. Confirm actual manufacturer part numbers, package/lead spacing, available stock, supplied-part quantities/spares and heat limits with the factory. The BOM intentionally does not guess supplier codes for generic/customer-supplied parts. / 料號、庫存、腳距、自備零件數量與耗損備品須由板廠核對，未填入猜測的料號。
4. Approve the assembly drawing and component orientation before production. / 先確認組裝方向、極性、腳位及報價再生產。

### 一般安裝範圍 / Default population

- Fit all 17 parts in the assembly BOM. C2 is **DNP** (optional); its center is (56.500, 31.500) mm, pads 1/2 are in the pad list. To populate C2, agree on its value and add it to both BOM and CPL.
- U1 on the PCB is a composite footprint for **two separate 1×8 female socket headers**, pitched 2.54 mm, row spacing 15.24 mm. The assembly aliases U1A/U1B refer to the left/right sockets; the actual PCB reference remains U1. They are not new PCB footprints. Install the ESP32-C3 SuperMini module into the sockets after soldering; it is not an SMT part nor included in the 17-piece count.
- L1 is the 3.5 mH 16×18 mm radial open-core inductor, pad spacing 12 mm. A customer-supplied inductor must match this spacing/size; verify suitability with the factory.
- Mounting holes, screws, external OLED, and ESP32 module itself are not populated in the assembly BOM.

## 座標與旋轉 / Coordinate and rotation convention

Manufacturing origin is the lower-left board corner, X to the right, Y upwards, matching the original Gerbers and drills. Units: mm. All components are on Top. The physical centers of the two U1 socket rows are calculated from their respective eight pads instead of using the composite footprint anchor (0,46). Each other component uses its KiCad footprint anchor.

The existing board uses custom footprint geometry, with native KiCad rotation 0° even where lead rows are vertical. The CPL therefore retains that native rotation convention, and uses a 0° placeholder for the two socket aliases. **Do not interpret 0° as a verified vendor-library orientation**; factory component orientation and centroid offsets must be checked against the top view and exact pad list before any automatic process. For manual insertion, the pad map is authoritative.

製造原點為板左下角，X 向右、Y 向上，所有零件位於正面。既有自訂封裝即使腳位排列為垂直，其 KiCad 原生角度仍為 0°；CPL 的角度不是已校準的板廠料庫角度。U1A/B 座標採各排母八孔中心。若用機器自動插裝，須由板廠校正角度與元件中心；人工插件以孔位表與組裝圖為準。

## 特別注意 / Critical orientation

- **Q1:** the actual PCB pad order from top to bottom is **C (pad 2), B (pad 3), E (pad 1)**. A common 2SC1815 TO-92 has E-C-B lead order when viewed from its flat face. Check the specific manufacturer's datasheet; manually form and insulate the leads where needed to match the PCB nets. Never infer pin assignment just from the body shape, and never insert an unverified substitution.
- **D1:** cathode stripe to right pad 1, NET_TANK_HI (after R2); anode to left pad 2, NET_TANK_SW.
- **C3:** positive lead to upper pad 1 (+5V); negative to lower pad 2 (GND).
- **J1:** terminal 1 (upper) is TANK_HI; terminal 2 (lower) is TANK_SW. Connector wire entry faces the right edge.
- **J2:** left to right GND, 3V3, SCL, SDA. **J3:** upper GPIO3, lower GND.
- Q1 腳位特別容易接錯：PCB 上方 C、中間 B、下方 E。先核對實際電晶體資料表，必要時交由代焊廠整腳及加絕緣。D1 色環朝右，C3 正極朝上。

## 檢查紀錄 / Verification

- Exported from the existing KiCad PCB with its drill/place origin (KiCad 10.0.8).
- The 17 default BOM and CPL assembly identifiers match exactly.
- All 53 component pad coordinates (including the two optional C2 pads) match the coordinates in the original plated drill file.
- Gerber ZIP includes all 12 existing manufacturing files, with byte-exact contents and successful ZIP integrity test.
- No real assembly, stock validation, factory DFM approval, electrical or RF performance test has been performed for this package. Do not treat it as a certified production release.
