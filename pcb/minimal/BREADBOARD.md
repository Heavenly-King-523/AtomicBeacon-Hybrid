# Minimal breadboard / 極簡版一般麵包板

[Back to minimal PCB / 返回極簡 PCB](README.md)

![Wiring diagram](../diagrams/minimal-breadboard.svg)

## Parts / 材料

- ESP32-C3 SuperMini (USB-C power / USB-C 供電).
- Standard solderless breadboard / 一般 30 排麵包板.
- One 220 Ω resistor / 220 Ω 電阻一顆.
- One **1618 / 352 — 3.5 mH (3500 µH) drum inductor** (16 × 18 mm, 12 mm lead spacing) **or** a hand-wound loop (0.3 mm enamelled copper wire, approx. 40 mm diameter, 20 turns).
- One insulated jumper / 一條絕緣跳線.

L1 search terms / 電感搜尋關鍵字：`1618 3.5mH 工字電感`、`16x18 3500uH 352 drum core inductor`。1618 is a size code; 352 is the inductance code, not a verified manufacturer MPN. / 1618 為尺寸代碼，352 為電感值代碼，實際廠牌料號與 12 mm 腳距須向賣家確認。

## Wiring / 接線

Position the module with USB at the top and use the actual board silkscreen to verify GPIO1 and GND. The example assumes 15.24 mm header spacing and a typical 7.62 mm breadboard center gap. Left and right banks are not internally connected across the center gap.

模組 USB 朝上；此範例左排插 B1–B8、右排 F1–F8。請確認實際模組的 GPIO1、GND 標示與腳距，不同版本如有差異應依腳位名稱調整。

| Part / 元件 | Hole 1 / 起點 | Hole 2 / 終點 |
|---|---|---|
| ESP32-C3 | B1–B8 | F1–F8 |
| 220 Ω resistor | H7 (GPIO1 via F7) | H12 |
| Drum inductor or loop | J12 (same row as H12) | J17 |
| GND jumper | G2 (GND via F2) | G17 (same row as J17) |

```
GPIO1 (F7) ─ H7 ─ 220 Ω ─ H12/J12 ─ antenna ─ J17/G17 ─ G2/F2 (GND)
```

H12 and J12 are separate holes on the same connected strip; G17 and J17 are likewise connected. The illustrated inductor lead positions are 12.7 mm apart; gently form the nominal 12 mm leads if needed without stressing the component, or use two insulated extensions and separate empty holes if they do not fit. Do not force multiple leads into the same hole. For a hand-wound loop, remove the enamel only at the two lead tips before connection. No power rail connection is required; the ESP32 is powered by USB.

電阻與電感不用擠在同一孔，只需在同一側的同一排即可導通。如果工字電感引腳太粗或腳距不合，可用絕緣延長導線接至各自獨立的孔位，不要硬塞。自製天線的兩端須去漆，線圈本身保留絕緣。無需連接電源軌；ESP32 透過 USB 供電。

## Watch placement and universal wiring / 手錶擺放與通用性

- Keep the insulated antenna body extremely close to the watch, preferably touching the case. Try different orientations. Avoid exposed metal leads touching a metallic case or bracelet.
- 電感或自製線圈與手錶越近越好，最好絕緣本體直接貼著錶殼，必要時調整角度。不要讓裸露焊腳接觸金屬錶殼或錶帶。
- Use either antenna without changing the circuit. The same layout is independent of the firmware-selected station. All supported channels were successfully tested by the user with the hand-wound antenna; WWVB 8-bit synchronization was also confirmed with the replacement drum inductor.
- 工字電感、自製線圈二選一；切換韌體電台不需修改線路。使用者先前已用自製線圈完成所有支援頻道的對時測試；替換成工字電感後亦已確認 WWVB 8-bit 成功對時。
- Keep the series 220 Ω resistor; no independent driver or transient clamp is fitted. GPIO current and transient margins are not measured. See [electrical limitations](README.md#electrical-limitations--電氣限制).

Hardware license: CERN-OHL-S-2.0.
