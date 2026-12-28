# GRKit

[English](README.md) | [简体中文](README.zh-Hans.md) | 繁體中文 | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [ไทย](README.th.md)

[![Tests](https://github.com/ahonn/grkit/actions/workflows/tests.yml/badge.svg)](https://github.com/ahonn/grkit/actions/workflows/tests.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue.svg)](LICENSE)

GRKit 為理光 GR III、GR IIIx 與 GR IV 加上底片濾鏡、XPan 等畫面比例、日期浮水印、光暈與顆粒，從記憶卡執行，不改韌體。拔出記憶卡，相機就恢復原狀。

<p>
  <img src="https://github.com/ahonn/grkit/raw/main/resources/images/grkit-root.zh-Hant.jpg" alt="ADJ 模式中的 GRKit 頁面" width="49%">
  <img src="https://github.com/ahonn/grkit/raw/main/resources/images/grkit-menu.zh-Hant.jpg" alt="MENU 自訂頁中的 GRKit 小節" width="49%">
</p>

照片：[MIKI Yoshihito](https://www.flickr.com/photos/mujitra/53311001084/)，[CC BY 2.0](https://creativecommons.org/licenses/by/2.0/)。

## 功能

拍攝時按下 ADJ 撥桿，選擇第 6 項 GRK。

- **底片風格**：Portra 400、Tri-X 400 等底片風格，可即時預覽，也能匯入自己的 LUT 與 Lightroom 預設集（[來源](effects/NOTICE.md)）。
- **構圖比例**：拍攝 XPan、2.35:1、16:9、4:3、5:4、7:6、1:1 或 3:4 照片，也可只顯示框線。
- **裁切**：把照片裁切為 35、40、50 或 70mm（GR IIIx 為 50 至 100mm）。
- **輔助線**：三分法、中心、黃金分割、對角線、黃金螺旋或動態對稱。
- **加印日期**：在照片上印日期，可選經典、GR1s 點陣或 GR II 樣式。
- **光暈**：在明亮光源周圍加上柔光與底片光暈。
- **邊框**：在完整照片外加細、寬或拍立得樣式的白色或黑色邊框。
- **粒紋感**：四段強度、四種大小的底片粒紋。
- **閃光燈**：為熱靴閃光燈提供閃光補償、按距離計算的閃光曝光，並可壓暗背景。
- **無線傳輸**：將在相機上預約的照片傳到電腦，可在家裡的 Wi-Fi 上使用 [LocalSend](https://localsend.org)，或用 AirDrop 直接傳到 Mac。
- **配方**：把風格與相機設定存成配方，或從 [grkit.app](https://grkit.app) 新增，一次切換。

開機後 GRKit 需要約 8 到 10 秒載入，GR IV 以及安裝或更新後的第一次開機會更久。在這之前相機使用原本的設定。完整設定在 MENU 自訂頁最後的 GRKit 小節。想自己寫模組，請見 [Writing a module](docs/modules.md)（英文）。

**快速啟動**：使用選用的[快速啟動韌體](resources/FASTBOOT.zh-Hant.md)，同一個 GRKit 安裝包在開機後很快就能載入。它在 grkit.app 的[快速啟動頁面](https://grkit.app/zh-hant/fastboot/)上以 Ricoh 官方韌體製作，以韌體更新的方式安裝。GRKit 本身從不寫入韌體。

## 支援機型

| 機型 | 實機測試 | 已支援 |
| --- | --- | --- |
| GR III、GR III HDF | 2.10、2.20 | 2.21 |
| GR IIIx、GR IIIx HDF | 1.60、1.70 | 1.71 |
| GR IV、GR IV HDF | 1.11、1.20 | 1.21 |
| GR IV Monochrome | 1.00 | 1.10、1.11 |

GR IV Monochrome 的底片風格只會列出黑白風格。其他機型與韌體版本目前不支援。如果 GRKit 在支援的相機上無法載入，請參考[韌體匯出指南](resources/DUMP.zh-Hant.md)。

> [!WARNING]
> GRKit 仍是實驗性專案，使用風險請自行承擔。
> 安裝時會開啟相機的 SD 腳本設定，之後需要手動關閉。如果 GRKit 出錯，相機可能卡在開機階段，安裝前請先閱讀[復原指南](resources/RECOVERY.zh-Hant.md)。

## 安裝

在 [grkit.app](https://grkit.app) 選好相機、模組和效果，再選擇一種方式：

- **直接寫入 SD 卡**：在電腦上用 Chrome 或 Edge 操作。之後要更新、解除安裝或增減模組和效果，也都在網站上完成。
- **下載 GRKit.zip**：依照壓縮檔內的 PDF 指南操作（[GR III 與 GR IIIx](resources/INSTALLATION.zh-Hant.md)、[GR IV](resources/INSTALLATION-GR4.zh-Hant.md)）。

只有第一次需要按住 MENU 開機。用 ZIP 更新時，替換卡中的 `SCRIPT` 資料夾即可，設定會保留在 `GRKIT` 裡。格式化記憶卡會刪除 GRKit，格式化前請先把 `GRKIT` 備份到電腦。

GRK 沒有出現時，先看 [grkit.app](https://grkit.app) 上的常見問題。如果還是不行，請提交[裝置回報](https://github.com/ahonn/grkit/issues/new?template=device-report.yml)，並附上 `GRKIT/REPORT.TXT`、`GRKIT/BOOT.TXT` 和 `SCRIPT/GRKIT/INSTALL.ERR`（如果有）。

## 從原始碼建置

需要 Rust 1.99 以上版本、支援 ARM 的 Clang 與 LLD，以及理光官方韌體檔案（儲存庫不含韌體）。

```sh
cargo install --path crates/grkit-cli --locked
grkit effects build --source effects --out build/effects
grkit build --target gr3-2.10 --firmware firmware/fwdc239b.bin --out build/runtime
for module in modules/*/; do grkit module build --dir "$module" --out "build/modules/$(basename "$module").GRM"; done
sh .github/scripts/install-guide-tools.sh build/guide-tools
sh .github/scripts/build-guides.sh grkit build/guide-tools build/guides
grkit package --single-build --build build/runtime --effects build/effects $(for m in build/modules/*.GRM; do printf -- '--module %s ' "$m"; done) \
  --guide build/guides/gr3/en.pdf --out dist/GRKit.zip
grkit verify --single-build dist/GRKit.zip
```

其他機型、部分模組或其他語言的指南，請見 [Build packages](CONTRIBUTING.md#build-packages)（英文）。

## 參與貢獻

請見 [CONTRIBUTING.md](CONTRIBUTING.md)（英文）。不論能不能用，都歡迎提交裝置回報，尤其是還沒經過實機測試的韌體。遇到問題或有疑問，可以填寫[問題回報表單](https://tally.so/r/Z9jRgB)；想提功能建議或為現有建議投票，可以到[功能建議看板](https://grkit.userjot.com)。也歡迎[請我喝杯咖啡](https://buymeacoffee.com/yuexunjiang)支持這個專案。

## 文件（英文）

- [架構](docs/architecture.md)
- [撰寫模組](docs/modules.md)與[模組參考](docs/module-reference.md)
- [快速啟動韌體](docs/fastboot.md)：供 SD 腳本使用的介面
- [發布流程](docs/releasing.md)
- [效果](effects/README.md)
- [網站](web/README.md)

## 授權

程式碼採用 [GNU Affero 通用公共授權條款 v3.0](LICENSE)（AGPL-3.0-only）。散布修改版，或透過網路向他人提供修改版時，必須以同一授權條款公開原始碼。每個安裝包都附有 `LICENSES.md`，列出包內檔案的授權。

- 效果採用 CC BY-SA 4.0 或 MIT 授權，詳見 [effects/NOTICE.md](effects/NOTICE.md)。
- 選單與取景畫面的文字使用 [Roboto Condensed](https://github.com/googlefonts/roboto-classic) 字型，採用 [SIL Open Font License 1.1](crates/grkit-core/assets/RobotoCondensed-LICENSE.txt)。
- 效果擬合方法移植自 [gr3-film-mods](https://github.com/idontknownihil/gr3-film-mods)，採用 [MIT 授權條款](crates/grkit-core/GR3_FILM_MODS_LICENSE.txt)。

RICOH 與 GR 是 Ricoh Company, Ltd. 的商標，底片名稱是各自所有者的商標。GRKit 是獨立專案，與理光及任何底片廠商皆無關聯。GRKit 的名稱、標誌和 App 圖示不在 AGPL 授權範圍內，請勿用於你自己的版本或 App。
