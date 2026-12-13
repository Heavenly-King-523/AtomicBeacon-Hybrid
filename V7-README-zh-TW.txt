v0.1.24-stability.7-hybrid — source candidate
以 v6 為基礎選擇性移植官方 main (799b142f84e2f329474b589a5bbbae9710e7eab5)。
USB 原生驅動保留；主迴圈先初始化 USB，共用狀態，Wi-Fi 由背景任務啟動。USB 可設定 Wi-Fi 並重啟，也可設定電腦時間。
保留三次重試及 AP fallback；新增全頻道掃描、重試功率調整、長按五秒 AP（待機時，放開才重啟）。
官方 MSF 修正及測試；預設 1-bit，WWVB 可選 8-bit 弱載波；LEDC 回報寫入共用日誌。
保留 Carousel、NVS 去重、設定長度檢查、雙頁日誌；Setup AP 提供手動日誌。
尚未完整移植官方所有 Wi-Fi 診斷、LED、自動儲存及手動獨立參數，也未完全統一 USB/HTTP handler。
未編譯、未實機測試。先備份 v5.1/v6 BIN，使用 Windows Builder 編譯。只上傳本機產生的 OTA，不要使用官方線上更新覆蓋改版。
