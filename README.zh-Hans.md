# GRKit

[English](README.md) | 简体中文 | [繁體中文](README.zh-Hant.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Español](README.es.md) | [ไทย](README.th.md)

[![Tests](https://github.com/ahonn/grkit/actions/workflows/tests.yml/badge.svg)](https://github.com/ahonn/grkit/actions/workflows/tests.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-blue.svg)](LICENSE)

GRKit 给理光 GR III、GR IIIx 和 GR IV 加上胶片滤镜、XPan 等画幅、日期水印、光晕和颗粒，从存储卡运行，无需刷机。拔掉存储卡，相机就恢复原样。

[安装](https://grkit.app/zh-hans/install/) · [使用文档](https://grkit.app/zh-hans/docs/) · [手机 App](https://grkit.app/zh-hans/app/) · [反馈问题](https://tally.so/r/Z9jRgB)

<p>
  <img src="https://github.com/ahonn/grkit/raw/main/resources/images/grkit-root.zh-Hans.jpg" alt="ADJ 模式中的 GRKit 页面" width="49%">
  <img src="https://github.com/ahonn/grkit/raw/main/resources/images/grkit-menu.zh-Hans.jpg" alt="MENU 自定义页中的 GRKit 小节" width="49%">
</p>

照片：[MIKI Yoshihito](https://www.flickr.com/photos/mujitra/53311001084/)，[CC BY 2.0](https://creativecommons.org/licenses/by/2.0/)。

## 功能

- **胶片风格**：Portra 400、Tri-X 400 等胶片风格，可实时预览，也能导入自己的 LUT 和 Lightroom 预设（[来源](effects/NOTICE.md)）。
- **画幅**：拍摄 XPan、2.35:1、16:9、4:3、5:4、7:6、1:1 或 3:4 照片，也可只显示框线。
- **裁切**：把照片裁切为 35、40、50 或 70mm（GR IIIx 为 50 至 100mm）。
- **辅助线**：三分法、中心、黄金分割、对角线、黄金螺线或动态对称。
- **加印日期**：在照片上印日期，可选经典、GR1s 点阵或 GR II 样式。
- **光晕**：在明亮光源周围加上柔光和胶片光晕，也能让细节更柔和。
- **边框**：在完整照片外加细、宽或拍立得样式的白色或黑色边框。
- **颗粒感**：四档强度、四种大小的胶片颗粒，可选相机自带或胶片风格，还能加上灰尘和划痕。
- **闪光灯**：为热靴闪光灯提供闪光补偿、按距离计算的闪光曝光，并可压暗背景。
- **无线传输**：把在相机上预约的照片传到电脑，可在家里的 Wi-Fi 上使用 [LocalSend](https://localsend.org)，或用 AirDrop 直接传到 Mac。
- **配方**：把风格和相机设置存成配方，或从 [grkit.app](https://grkit.app) 添加，一步切换。

## 支持的机型

| 机型 | 真机测试 | 已支持 |
| --- | --- | --- |
| GR III、GR III HDF | 2.10、2.20 | 2.21 |
| GR IIIx、GR IIIx HDF | 1.60、1.70 | 1.71 |
| GR IV、GR IV HDF | 1.11、1.20 | 1.21 |
| GR IV Monochrome | 1.00 | 1.10、1.11 |

GR IV Monochrome 的胶片风格只列出黑白风格。其他机型和固件版本暂不支持。如果 GRKit 在受支持的相机上无法加载，请看[固件导出指南](resources/DUMP.zh-Hans.md)。

## 安装

> [!WARNING]
> GRKit 仍是实验性项目，使用风险自负。
> 安装时会打开相机的 SD 脚本设置，之后需要手动关闭。如果 GRKit 出错，相机可能卡在开机阶段，安装前请先读[恢复指南](resources/RECOVERY.zh-Hans.md)。

在 [grkit.app](https://grkit.app) 选好相机、模块和效果，然后任选一种方式：

- **直接写入 SD 卡**：在电脑上用 Chrome 或 Edge 操作。以后更新、卸载或增删模块和效果，也都在网站上完成。
- **下载 GRKit.zip**：按包里的 PDF 指南操作（[GR III 和 GR IIIx](resources/INSTALLATION.zh-Hans.md)、[GR IV](resources/INSTALLATION-GR4.zh-Hans.md)）。

只有第一次需要按住 MENU 开机。用 ZIP 更新时，替换卡里的 `SCRIPT` 文件夹即可，设置保存在 `GRKIT` 里。格式化存储卡会删掉 GRKit，格式化前先把 `GRKIT` 备份到电脑。

## 使用

拍摄时按下 ADJ 拨杆，选择第 6 项 GRK。开机后 GRKit 需要约 8 到 10 秒加载，GR IV 以及安装或更新后的第一次开机会更久。在此之前相机使用原本的设置。完整设置在 MENU 自定义页最后的 GRKit 小节。

**快速启动**：使用可选的[快速启动固件](resources/FASTBOOT.zh-Hans.md)，同一个 GRKit 安装包在开机后很快就能加载。它在 grkit.app 的[快速启动页面](https://grkit.app/zh-hans/fastboot/)上用 Ricoh 官方固件制作，以固件更新的方式安装。GRKit 本身从不写入固件。

## 手机 App

GRKit App 支持 iPhone（[App Store](https://apps.apple.com/app/id6839017720)）和 Android（[Google Play](https://play.google.com/store/apps/details?id=studio.techflow.grkit.android)），通过相机的 Wi-Fi 更新 GRKit，管理胶片风格、配方和模块，以及更改设置。首次安装不能用 App 完成，请先把 GRKit 装到存储卡上。

## 帮助与反馈

- **GRK 没有出现**：按[这里的步骤](https://grkit.app/zh-hans/docs/grk-not-showing/)排查。
- **还是没解决，或有其他疑问**：填写[问题反馈表单](https://tally.so/r/Z9jRgB)。
- **在自己的相机上试过了**：不管能不能用，都欢迎提交[设备报告](https://github.com/ahonn/grkit/issues/new?template=device-report.yml)，尤其是还没经过真机测试的固件。请附上 `GRKIT/REPORT.TXT`、`GRKIT/BOOT.TXT` 和 `SCRIPT/GRKIT/INSTALL.ERR`（如果有）。
- **想要新功能**：到[功能建议看板](https://grkit.userjot.com)提建议或投票。

## 参与开发

从源码构建或提交改动，见 [CONTRIBUTING.md](CONTRIBUTING.md)。以下文档均为英文：

- [架构](docs/architecture.md)
- [编写模块](docs/modules.md)和[模块参考](docs/module-reference.md)
- [快速启动固件](docs/fastboot.md)：供 SD 脚本使用的接口
- [Wi-Fi 服务](docs/wifi-service.md)
- [发布流程](docs/releasing.md)
- [效果](effects/README.md)
- [网站](web/README.md)

喜欢 GRKit 的话，欢迎[请我喝杯咖啡](https://buymeacoffee.com/yuexunjiang)。

## 许可

代码采用 [GNU Affero 通用公共许可证 v3.0](LICENSE)（AGPL-3.0-only）。分发修改版，或通过网络向他人提供修改版时，必须以同一许可证公开源代码。每个安装包都带有 `LICENSES.md`，列出包内文件的许可。

- 效果采用 CC BY-SA 4.0 或 MIT 许可，详见 [effects/NOTICE.md](effects/NOTICE.md)。
- 菜单和取景画面的文字使用 [Roboto Condensed](https://github.com/googlefonts/roboto-classic) 字体，采用 [SIL Open Font License 1.1](crates/grkit-core/assets/RobotoCondensed-LICENSE.txt)。
- 效果拟合方法移植自 [gr3-film-mods](https://github.com/idontknownihil/gr3-film-mods)，采用 [MIT 许可证](crates/grkit-core/GR3_FILM_MODS_LICENSE.txt)。
- 胶片颗粒参照 [spektrafilm](https://github.com/andreavolpato/spektrafilm) 的颗粒模型。

RICOH 和 GR 是 Ricoh Company, Ltd. 的商标，胶片名称是各自所有者的商标。GRKit 是独立项目，与理光及任何胶片厂商均无关联。GRKit 的名称、标志和 App 图标不在 AGPL 许可范围内，请勿用于你自己的版本或 App。
