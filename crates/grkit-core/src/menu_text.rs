//! The camera menu text in each menu language, and the label table that the
//! installer copies after the picture scratch (`runtime/abi.h`).
//!
//! The menu shows the language of the camera if it is a menu language, and
//! English otherwise. Effect names stay as their definitions give them.

use anyhow::{bail, ensure, Result};

use crate::language::Language;

/// The size of the text area after the picture scratch.
pub const TEXT_SIZE: usize = 40192;
/// Where the Image Control summaries start in the text area. The label table
/// must end before it. The summaries of `abi::MAX_COUNT` records end before the
/// value of a group page (`abi`), which leaves 104 bytes after them.
pub const TEXT_SUMMARY: usize = 19584;
/// The last 24 bytes of the text area: the parameter page title of a GRKit
/// session. Words: the page, its vtable, the descriptor of the effect name,
/// then the descriptor of the Partial Color row of a monochrome effect.
pub const TEXT_PARAMETER_TITLE: usize = TEXT_SIZE - 24;
/// The 736 bytes before the parameter page title: the native settings page of
/// a GRKit session (`runtime/menu.c`).
pub const TEXT_SETTINGS: usize = TEXT_PARAMETER_TITLE - 736;
/// The units of the value of a group page in MENU and on the ADJ root, with
/// its NUL: the titles of its children that are on, joined by a slash.
pub const GROUP_UNITS: usize = 256;
/// The value of a group page, before the native settings page.
pub const TEXT_GROUP_VALUE: usize = TEXT_SETTINGS - 2 * GROUP_UNITS;
/// The units of the longest string with its NUL, and of each summary slot.
pub const SUMMARY_UNITS: usize = 32;
/// UTF-16 units of a text with more than one line, which only a box shows:
/// `RECIPE_UNITS` of `runtime/services.h`.
const BOX_UNITS: usize = 96;
/// The number of strings in each language (`GRKIT_TEXT_STRINGS`).
pub const STRINGS: usize = 147;
/// The project address that About GRKit shows.
const PROJECT: &str = "github.com/ahonn/grkit";
/// The longest effect name in a record.
const NAME_UNITS: usize = 16;

/// The words of one menu language. Each list follows the rows of its module
/// after Off. The Chinese and Japanese words reuse the terms of the camera
/// menus where they have them (关闭/關閉, 弱/中/强, 颗粒感/粒紋感; オフ, 粒状感,
/// 9分割, 画面中央, 弱/中/強). Guides avoids the name of the native grid
/// (网格线, グリッド), as the camera has its own. The effects module has its own name
/// (Film Look, 胶片风格, 底片風格, フィルムルック), so that it differs from the
/// native Image Control.
/// The Date Imprint names follow the GR II menu (Date Imprint, 日付入れ撮影 in
/// its firmware), with the short Chinese name 加印日期.
/// The Korean words use the camera terms too (켜짐/꺼짐, 약/중/강, 입자감,
/// 화상비율, 9분할, 화면 중앙). The camera's Korean font draws only the 2350
/// Hangul syllables of KS X 1001 and ASCII, so each Korean text keeps to them.
/// The Spanish words use the terms of the Spanish camera menus (Off/On,
/// Ajustes de pantalla, Ajustes de toma, Guardar ajustes, Renombrar, Borrar)
/// and keep to Latin-1.
/// The camera's Chinese and Japanese fonts draw each of these characters only
/// while the camera language is that language, which is when the menu shows
/// them.
struct Words {
    /// Between a module name and its value in a summary.
    separator: &'static str,
    image_control: &'static str,
    /// Before the version in the About row.
    version: &'static str,
    off: &'static str,
    /// The name in the summary of module management (runtime/manage.h).
    modules: &'static str,
    /// The MENU row of the module files past the limit
    /// (runtime/menu_section.h).
    not_loaded: &'static str,
    /// The Modules summary after a change that applies at the next start.
    restart: &'static str,
    safe_mode: &'static str,
    /// The row that turns a module or an effect on or off, and its On value.
    enable: &'static str,
    on: &'static str,
    /// The MENU row of the switch that turns all modules off and on again.
    enable_grkit: &'static str,
    /// The MENU row that decides the switch at each start, and its value
    /// that keeps the switch of the last session. Its other values are the
    /// On and Off of the switch.
    enable_at_start: &'static str,
    keep_last: &'static str,
    /// The Mode Dial row of GRKit Settings in MENU, and the action of a user
    /// mode that saves the current settings in it. The positions have the
    /// names of the dial, the same in each language.
    mode_dial: &'static str,
    dial_save: &'static str,
    /// The confirm before Save Current Settings overwrites the native slot of
    /// a user mode (before and after the name of the user mode).
    dial_overwrite: (&'static str, &'static str),
    /// The GRKit Settings row of MENU and the title of its page.
    grkit_settings: &'static str,
    /// The Distance Unit row of Display Settings, then its two values.
    distance_unit: &'static str,
    meters: &'static str,
    feet: &'static str,
    /// The Uncropped RAW row of GRKit Settings: a DNG keeps the whole picture
    /// of the sensor. Its values are On and Off.
    uncropped_raw: &'static str,
    /// The Simplified Info. Battery row of Display Settings. Its values are
    /// the Off and On of the switch.
    battery_simple: &'static str,
    /// The Display Settings row of GRKit Settings and the title of its page,
    /// which holds the display settings of the core.
    display_settings: &'static str,
    /// The Shutdown Screen row of GRKit Settings and the title of its page.
    shutdown_settings: &'static str,
    /// The Shooting Settings row of GRKit Settings and the title of its page.
    shooting_settings: &'static str,
    /// The Custom Picture row of Shutdown Screen, which shows the picture of
    /// the user at the power-off. Its values are the Off and On of the switch.
    shutdown_screen: &'static str,
    /// The Show Text row of Shutdown Screen: the shot counts and
    /// the firmware version that the camera draws over the picture of the
    /// power-off. Its values are the Off and On of the switch.
    shutdown_text: &'static str,
    /// The Effect Icons in Playback row of Display Settings: the GRKit settings
    /// of a photo as icons on the first page of the detailed information of
    /// playback. Its values are the Off and On of the switch.
    playback_info: &'static str,
    /// The Battery Percentage row of Display Settings. Its values are the Off
    /// and On of the switch.
    battery_percent: &'static str,
    /// The MENU row that orders the module pages in the GRKit root of ADJ.
    adj_order: &'static str,
    /// The places of a module on the ADJ Order page: its own entry 1 to 4 of
    /// the ADJ toolbar, before GRKit, and Hidden, where ADJ does not show it.
    adj_pins: [&'static str; 4],
    adj_hidden: &'static str,
    /// The settings row that lists the options of a module page.
    options: &'static str,
    /// The settings row that orders the options of a module page.
    order: &'static str,
    /// The Partial Color row of the parameter page of a monochrome effect.
    keep_color: &'static str,
    /// The Partial Color Base row of Shooting Settings, then its values: the
    /// looks whose colors a kept color has (`keep_color::LOOKS`).
    keep_look: &'static str,
    look_standard: &'static str,
    look_vivid: &'static str,
    look_positive: &'static str,
    /// The MENU row of the GRKit switch, its version, and its project.
    about: &'static str,
    project: &'static str,
    /// The settings row of Film Look that opens the Fn adjustments of
    /// the effect.
    adjustments: &'static str,
    /// The settings row of Film Look that selects the effect.
    film: &'static str,
    /// The Follow Film row of Film Look: a choice of an effect with a film
    /// sets the Grain and Halation settings of that film.
    follow_film: &'static str,
    /// The Exposure Preview row of Shooting Settings: Off keeps the live view
    /// of stills bright in M and with exposure compensation.
    exposure_preview: &'static str,
    /// The UTC Offset row of Shooting Settings: the offset of the camera
    /// clock from UTC in the Exif tags of each picture. Its values are Off
    /// and the offsets, as "UTC+05:30", which need no text.
    utc_offset: &'static str,
    /// The focus settings of the core (runtime/focus.h): the Focus Settings
    /// row of GRKit Settings and the title of its page, its rows Low-Light
    /// AF, AF-C Fast, AF to Snap, and Snap Distances, then the values Native
    /// and Near of Snap Distances, then the row Snap Dial
    /// (runtime/snap_dial.h). The values of the other rows are the Off and On
    /// of the switch.
    focus: [&'static str; 8],
    /// The guides of an options page: OK turns the option on or off, MENU
    /// goes back with the changes. The OK guide has the width of the native
    /// word (OK, 确定, 決定): empty keeps the native word.
    turn: &'static str,
    back: &'static str,
    /// The page of camera recipes (runtime/recipe_page.h): the undo row,
    /// the save row, the toast after a save (before the name), the confirm
    /// of a delete (before and after the name), the message when the
    /// recipes are full, the label and message of a recipe whose effect is
    /// not installed, and the name of a recipe without a look.
    recipe_undo: &'static str,
    recipe_save: &'static str,
    recipe_saved: &'static str,
    recipe_delete: (&'static str, &'static str),
    recipe_full: &'static str,
    recipe_missing: &'static str,
    recipe_name: &'static str,
    /// The message of a recipe with a native value that this camera does
    /// not have.
    recipe_unsupported: &'static str,
    /// The message after an apply that left out the Grain of the recipe: no
    /// Grain module runs.
    recipe_no_grain: &'static str,
    /// The buttons of the box that Fn on a camera recipe shows: Rename, which
    /// opens the keyboard of the camera, and Delete. The words are those of
    /// the native Customize rows (Rename, 重命名, 名称変更, 이름 변경) and of
    /// the native Delete (删除, 刪除, 消去, 삭제).
    recipe_actions: [&'static str; 2],
    /// The Apply row of the page of a recipe in MENU.
    recipe_apply: &'static str,
    recipe_view: &'static str,
    /// The row of the page of a recipe in MENU that writes the current
    /// settings into the recipe.
    recipe_update: &'static str,
    /// The message after an apply that left out a setting of a module that
    /// is not loaded, for each module of `recipes::setting_modules`: Glow,
    /// Border, Grain, then Dust & Scratches.
    recipe_no_module: [&'static str; 4],
    /// The mark after the name of a recipe whose effect is not installed.
    recipe_missing_mark: &'static str,
    /// The first row of Recipes in a RAW development whose settings match no
    /// row.
    develop_current: &'static str,
    /// The first row of the recipes, which resets the look, and the mark after
    /// the name of a recipe whose settings the person changed since its apply.
    recipe_state: [&'static str; 2],
    /// The names of the native Image Control types in the order of
    /// `grkit_core::native::TYPES`, as the camera menus name them. The last
    /// seven are the types of GR IV Monochrome, with the names of its
    /// firmware.
    native_types: [&'static str; 21],
    /// The GRKit Settings row of an update over Wi-Fi that waits for its
    /// confirmation, which About GRKit also opens; its values: not now, and
    /// install it; then the confirm before and after the version.
    update: [&'static str; 4],
    /// The rows of the Wireless Transfer page (runtime/wireless.h) and their values,
    /// then the text of each `WIRELESS_DETAIL_*` (`RUNS`).
    wireless: [&'static str; 32],
}

const ENGLISH: Words = Words {
    separator: ": ",
    image_control: "Film Look",
    version: "Version",
    off: "Off",
    modules: "Modules",
    not_loaded: "Not Loaded",
    restart: "Restart to apply",
    safe_mode: "Safe mode",
    enable: "Enable",
    on: "On",
    enable_grkit: "Enable GRKit",
    enable_at_start: "Enable at Start",
    keep_last: "Keep Last",
    mode_dial: "Mode Dial",
    dial_save: "Save Current Settings",
    dial_overwrite: ("Overwrite ", "?"),
    grkit_settings: "GRKit Settings",
    distance_unit: "Distance Unit",
    meters: "Meters",
    feet: "Feet",
    uncropped_raw: "Uncropped RAW",
    battery_simple: "Simplified Info. Battery",
    display_settings: "Display Settings",
    shutdown_settings: "Shutdown Screen",
    shooting_settings: "Shooting Settings",
    shutdown_screen: "Custom Picture",
    shutdown_text: "Show Text",
    playback_info: "Effect Icons in Playback",
    battery_percent: "Battery Percentage",
    adj_order: "ADJ Order",
    adj_pins: ["Top 1", "Top 2", "Top 3", "Top 4"],
    adj_hidden: "Hidden",
    options: "Options",
    order: "Order",
    keep_color: "Partial Color",
    keep_look: "Partial Color Base",
    look_standard: "Standard",
    look_vivid: "Vivid",
    look_positive: "Positive Film",
    about: "About GRKit",
    project: "Project",
    adjustments: "Parameters",
    film: "Film Stock",
    follow_film: "Follow Film",
    exposure_preview: "Exposure Preview",
    utc_offset: "UTC Offset",
    focus: [
        "Focus Settings",
        "Low-Light AF",
        "AF-C Fast",
        "AF to Snap",
        "Snap Distances",
        "Native",
        "Near",
        "Snap Dial",
    ],
    turn: "",
    back: "Back",
    recipe_undo: "Restore Previous Settings",
    recipe_save: "Save Settings",
    recipe_saved: "Saved: ",
    recipe_delete: ("Delete ", "?"),
    recipe_full: "Full. Fn on a recipe deletes it",
    recipe_missing: "Effect not installed",
    recipe_name: "Recipe",
    recipe_unsupported: "Not available on this camera",
    recipe_no_grain: "Grain needs the Grain module",
    recipe_actions: ["Rename", "Delete"],
    recipe_apply: "Apply",
    recipe_view: "View",
    recipe_update: "Update",
    recipe_no_module: [
        "Glow needs the Glow module",
        "Border needs the Border module",
        "Grain needs the Grain module",
        "Add the Dust & Scratches module",
    ],
    recipe_missing_mark: "effect missing",
    develop_current: "Current Settings",
    recipe_state: ["Default", "Modified"],
    native_types: [
        "Standard",
        "Vivid",
        "Monotone",
        "Soft Monotone",
        "Hard Monotone",
        "Hi-Contrast B&W",
        "Negative Film",
        "Positive Film",
        "Bleach Bypass",
        "Retro",
        "HDR Tone",
        "Cross Processing",
        "Cinema (Yellow)",
        "Cinema (Green)",
        "Standard",
        "Soft",
        "Hi-Contrast",
        "Grainy",
        "Solid",
        "HDR Tone",
        "Solarized Effect",
    ],
    update: ["Update", "Install", "Install GRKit ", "?"],
    wireless: [
        "Send Photos",
        "Send With",
        "Wi-Fi Network",
        "Forget Network",
        "Not Set",
        "Search Again",
        "Connecting",
        "Done",
        "Failed",
        "Searching",
        "None Reserved",
        "Wrong Password",
        "Network Not Found",
        "Open LocalSend",
        "Choose Device",
        "Declined",
        "Accept on Device",
        "Not Installed",
        "Phone Is Using Camera",
        "Wireless LAN did not start",
        "Set AirDrop to Everyone",
        "Stop",
        "Sending #/@",
        "# sent",
        "Stop sending?",
        "Choose Device (#)",
        "# (@ min)",
        "Sending #%",
        "Enter the Wi-Fi password",
        "Send",
        "Send JPG",
        "Send RAW",
    ],
};

const SIMPLIFIED_CHINESE: Words = Words {
    separator: "：",
    image_control: "胶片风格",
    version: "版本",
    off: "关闭",
    modules: "模块",
    not_loaded: "未加载",
    restart: "重新开机后生效",
    safe_mode: "安全模式",
    enable: "启用",
    on: "开启",
    enable_grkit: "启用 GRKit",
    enable_at_start: "开机启用",
    keep_last: "保持上次",
    mode_dial: "模式转盘",
    dial_save: "保存当前设置",
    dial_overwrite: ("覆盖", "？"),
    grkit_settings: "GRKit 设置",
    distance_unit: "距离单位",
    meters: "米",
    feet: "英尺",
    uncropped_raw: "RAW 不裁切",
    battery_simple: "简单信息电量",
    display_settings: "显示设置",
    shutdown_settings: "关机画面",
    shooting_settings: "拍摄设置",
    shutdown_screen: "自定义图片",
    shutdown_text: "显示文字",
    playback_info: "重播效果图标",
    battery_percent: "电量百分比",
    adj_order: "ADJ 菜单顺序",
    adj_pins: ["顶栏 1", "顶栏 2", "顶栏 3", "顶栏 4"],
    adj_hidden: "隐藏",
    options: "可选项",
    order: "顺序",
    keep_color: "局部色彩",
    keep_look: "局部色彩风格",
    look_standard: "标准",
    look_vivid: "鲜艳",
    look_positive: "正片",
    about: "关于 GRKit",
    project: "项目地址",
    adjustments: "效果参数",
    film: "胶卷",
    follow_film: "跟随胶卷",
    exposure_preview: "曝光预览",
    utc_offset: "UTC 时差",
    focus: [
        "对焦设置",
        "弱光 AF",
        "AF-C 快速",
        "AF 转 Snap",
        "Snap 距离",
        "原生",
        "近距离",
        "Snap 拨盘",
    ],
    turn: "切换",
    back: "返回",
    recipe_undo: "恢复之前的设置",
    recipe_save: "保存设置",
    recipe_saved: "已保存：",
    recipe_delete: ("删除", "？"),
    recipe_full: "配方已满，在配方上按 Fn 可删除",
    recipe_missing: "未安装此效果",
    recipe_name: "配方",
    recipe_unsupported: "此相机不支持这个配方",
    recipe_no_grain: "颗粒感需要颗粒感模块",
    recipe_actions: ["重命名", "删除"],
    recipe_apply: "应用",
    recipe_view: "查看",
    recipe_update: "更新",
    recipe_no_module: [
        "光晕需要光晕模块",
        "边框需要边框模块",
        "颗粒感需要颗粒感模块",
        "灰尘与划痕需要同名模块",
    ],
    recipe_missing_mark: "缺少效果",
    develop_current: "当前设置",
    recipe_state: ["默认", "已修改"],
    native_types: [
        "标准",
        "鲜艳",
        "单色",
        "柔和单色",
        "硬调单色",
        "高对比度黑白",
        "负片",
        "正片",
        "漂白效果",
        "复古",
        "HDR 色调",
        "交叉冲印",
        "电影（黄）",
        "电影（绿）",
        "标准",
        "柔和",
        "高对比度",
        "颗粒感",
        "无颗粒感",
        "HDR色调",
        "中途曝光效果",
    ],
    update: ["更新", "安装", "安装 GRKit ", "？"],
    wireless: [
        "发送照片",
        "传输方式",
        "Wi-Fi 网络",
        "忘记此网络",
        "未设置",
        "重新搜索",
        "正在连接",
        "已完成",
        "失败",
        "正在搜索",
        "没有预约照片",
        "密码错误",
        "找不到网络",
        "请打开 LocalSend",
        "请选择设备",
        "对方已拒绝",
        "请在设备上接受",
        "程序未安装",
        "手机正在使用相机",
        "无法开启无线 LAN",
        "请将 AirDrop 设为所有人",
        "停止",
        "正在发送 #/@",
        "已发送 # 张",
        "停止发送？",
        "选择设备（# 张）",
        "# 张（@ 分钟）",
        "正在发送 #%",
        "请输入 Wi-Fi 密码",
        "发送",
        "发送JPEG",
        "发送RAW",
    ],
};

const TRADITIONAL_CHINESE: Words = Words {
    separator: "：",
    image_control: "底片風格",
    version: "版本",
    off: "關閉",
    modules: "模組",
    not_loaded: "未載入",
    restart: "重新開機後生效",
    safe_mode: "安全模式",
    enable: "啟用",
    on: "開啟",
    enable_grkit: "啟用 GRKit",
    enable_at_start: "開機啟用",
    keep_last: "保持上次",
    mode_dial: "模式轉盤",
    dial_save: "儲存目前設定",
    dial_overwrite: ("覆蓋", "？"),
    grkit_settings: "GRKit 設定",
    distance_unit: "距離單位",
    meters: "公尺",
    feet: "英尺",
    uncropped_raw: "RAW 不裁切",
    battery_simple: "簡單資訊電量",
    display_settings: "顯示設定",
    shutdown_settings: "關機畫面",
    shooting_settings: "拍攝設定",
    shutdown_screen: "自訂圖片",
    shutdown_text: "顯示文字",
    playback_info: "播放效果圖示",
    battery_percent: "電量百分比",
    adj_order: "ADJ 選單順序",
    adj_pins: ["頂欄 1", "頂欄 2", "頂欄 3", "頂欄 4"],
    adj_hidden: "隱藏",
    options: "可選項",
    order: "順序",
    keep_color: "局部色彩",
    keep_look: "局部色彩風格",
    look_standard: "標準",
    look_vivid: "鮮豔",
    look_positive: "正片",
    about: "關於 GRKit",
    project: "專案網址",
    adjustments: "效果參數",
    film: "膠卷",
    follow_film: "跟隨膠卷",
    exposure_preview: "曝光預覽",
    utc_offset: "UTC 時差",
    focus: [
        "對焦設定",
        "弱光 AF",
        "AF-C 快速",
        "AF 轉 Snap",
        "Snap 距離",
        "原生",
        "近距離",
        "Snap 撥盤",
    ],
    turn: "切換",
    back: "返回",
    recipe_undo: "恢復先前的設定",
    recipe_save: "儲存設定",
    recipe_saved: "已儲存：",
    recipe_delete: ("刪除", "？"),
    recipe_full: "配方已滿，在配方上按 Fn 可刪除",
    recipe_missing: "未安裝此效果",
    recipe_name: "配方",
    recipe_unsupported: "此相機不支援這個配方",
    recipe_no_grain: "粒紋感需要粒紋感模組",
    recipe_actions: ["重命名", "刪除"],
    recipe_apply: "套用",
    recipe_view: "檢視",
    recipe_update: "更新",
    recipe_no_module: [
        "光暈需要光暈模組",
        "邊框需要邊框模組",
        "粒紋感需要粒紋感模組",
        "灰塵與刮痕需要同名模組",
    ],
    recipe_missing_mark: "缺少效果",
    develop_current: "目前設定",
    recipe_state: ["預設", "已修改"],
    native_types: [
        "標準",
        "鮮豔",
        "單色",
        "柔和單色",
        "硬調單色",
        "高對比度黑白",
        "負片",
        "正片",
        "漂白效果",
        "復古",
        "HDR 色調",
        "交叉沖印",
        "電影（黃）",
        "電影（綠）",
        "標準",
        "柔和",
        "高對比度",
        "顆粒感",
        "無顆粒感",
        "HDR色調",
        "中途曝光效果",
    ],
    update: ["更新", "安裝", "安裝 GRKit ", "？"],
    wireless: [
        "傳送照片",
        "傳輸方式",
        "Wi-Fi 網路",
        "忘記此網路",
        "未設定",
        "重新搜尋",
        "正在連線",
        "已完成",
        "失敗",
        "正在搜尋",
        "沒有預約照片",
        "密碼錯誤",
        "找不到網路",
        "請開啟 LocalSend",
        "請選擇裝置",
        "對方已拒絕",
        "請在裝置上接受",
        "程式未安裝",
        "手機正在使用相機",
        "無法開啟無線 LAN",
        "請將 AirDrop 設為所有人",
        "停止",
        "正在傳送 #/@",
        "已傳送 # 張",
        "停止傳送？",
        "選擇裝置（# 張）",
        "# 張（@ 分鐘）",
        "正在傳送 #%",
        "請輸入 Wi-Fi 密碼",
        "傳送",
        "傳送JPEG",
        "傳送RAW",
    ],
};

const JAPANESE: Words = Words {
    // A full-width colon would push a long name and a 13-character effect
    // name under the icon column. The half-width colon keeps them clear.
    separator: ":",
    image_control: "フィルムルック",
    version: "バージョン",
    off: "オフ",
    modules: "モジュール",
    not_loaded: "未読み込み",
    restart: "再起動後に反映",
    safe_mode: "セーフモード",
    enable: "有効",
    on: "オン",
    enable_grkit: "GRKit を有効",
    enable_at_start: "起動時に有効",
    keep_last: "前回のまま",
    mode_dial: "モードダイヤル",
    dial_save: "現在の設定を保存",
    dial_overwrite: ("", "に上書きしますか?"),
    grkit_settings: "GRKit 設定",
    distance_unit: "距離の単位",
    meters: "メートル",
    feet: "フィート",
    uncropped_raw: "RAW クロップなし",
    battery_simple: "簡易情報の電池",
    display_settings: "表示設定",
    shutdown_settings: "終了画面",
    shooting_settings: "撮影設定",
    shutdown_screen: "カスタム画像",
    shutdown_text: "文字を表示",
    playback_info: "再生時の効果アイコン",
    battery_percent: "バッテリー残量の%表示",
    adj_order: "ADJ メニューの順番",
    adj_pins: ["上段 1", "上段 2", "上段 3", "上段 4"],
    adj_hidden: "非表示",
    options: "オプション",
    order: "順番",
    keep_color: "パートカラー",
    keep_look: "パートカラーの色",
    look_standard: "スタンダード",
    look_vivid: "ビビッド",
    look_positive: "ポジフィルム調",
    about: "GRKit について",
    project: "プロジェクト",
    adjustments: "パラメーター",
    film: "フィルム銘柄",
    follow_film: "フィルムに連動",
    exposure_preview: "露出プレビュー",
    utc_offset: "UTC との時差",
    focus: [
        "フォーカス設定",
        "低輝度AF",
        "AF-C高速",
        "AFでスナップ",
        "スナップ距離",
        "標準",
        "近距離",
        "スナップダイヤル",
    ],
    turn: "切替",
    back: "戻る",
    recipe_undo: "前の設定に戻す",
    recipe_save: "設定を保存",
    recipe_saved: "保存しました:",
    recipe_delete: ("", "を削除しますか?"),
    recipe_full: "上限です。Fn でレシピを削除",
    recipe_missing: "エフェクト未インストール",
    recipe_name: "レシピ",
    recipe_unsupported: "このカメラでは使えません",
    recipe_no_grain: "粒状感には粒状感モジュールが必要",
    recipe_actions: ["名称変更", "消去"],
    recipe_apply: "適用",
    recipe_view: "詳細",
    recipe_update: "更新",
    recipe_no_module: [
        "グローにはグローモジュールが必要",
        "ボーダーにはボーダーモジュールが必要",
        "粒状感には粒状感モジュールが必要",
        "ホコリとキズには同名のモジュールが必要",
    ],
    recipe_missing_mark: "エフェクトなし",
    develop_current: "現在の設定",
    recipe_state: ["デフォルト", "変更あり"],
    native_types: [
        "スタンダード",
        "ビビッド",
        "モノトーン",
        "ソフトモノトーン",
        "ハードモノトーン",
        "ハイコントラスト白黒",
        "ネガフィルム調",
        "ポジフィルム調",
        "ブリーチバイパス",
        "レトロ",
        "HDR調",
        "クロスプロセス",
        "シネマ調(イエロー)",
        "シネマ調(グリーン)",
        "スタンダード",
        "ソフト",
        "ハイコントラスト",
        "グレイニー",
        "ソリッド",
        "HDR調",
        "ソラリゼーション調",
    ],
    update: [
        "アップデート",
        "インストール",
        "GRKit ",
        " をインストールしますか？",
    ],
    wireless: [
        "写真を送信",
        "送信方法",
        "Wi-Fiネットワーク",
        "ネットワークを削除",
        "未設定",
        "再検索",
        "接続中",
        "完了",
        "失敗",
        "検索中",
        "転送予約なし",
        "パスワード違い",
        "ネットワークなし",
        "LocalSendを開く",
        "機器を選択",
        "拒否されました",
        "機器で承認",
        "未インストール",
        "スマホが使用中",
        "無線LANをオンにできません",
        "AirDropを「すべての人」に",
        "停止",
        "送信中 #/@",
        "#枚を送信しました",
        "送信を停止しますか？",
        "機器を選択（#枚）",
        "#枚（@分）",
        "送信中 #%",
        "Wi-Fiのパスワードを入力",
        "送信",
        "JPEG送信",
        "RAW送信",
    ],
};

const KOREAN: Words = Words {
    separator: ": ",
    image_control: "필름 룩",
    version: "버전",
    off: "꺼짐",
    modules: "모듈",
    not_loaded: "로드되지 않음",
    restart: "재시작 후 적용",
    safe_mode: "안전 모드",
    enable: "사용",
    on: "켜짐",
    enable_grkit: "GRKit 사용",
    enable_at_start: "시작 시 사용",
    keep_last: "이전 상태",
    mode_dial: "모드 다이얼",
    dial_save: "현재 설정 저장",
    dial_overwrite: ("", " 덮어쓰기?"),
    grkit_settings: "GRKit 설정",
    distance_unit: "거리 단위",
    meters: "미터",
    feet: "피트",
    uncropped_raw: "RAW 크롭 없음",
    battery_simple: "간이 정보 배터리",
    display_settings: "표시 설정",
    shutdown_settings: "종료 화면",
    shooting_settings: "촬영 설정",
    shutdown_screen: "사용자 지정 이미지",
    shutdown_text: "텍스트 표시",
    playback_info: "재생 효과 아이콘",
    battery_percent: "배터리 잔량 % 표시",
    adj_order: "ADJ 메뉴 순서",
    adj_pins: ["상단 1", "상단 2", "상단 3", "상단 4"],
    adj_hidden: "숨김",
    options: "옵션",
    order: "순서",
    keep_color: "파트 컬러",
    keep_look: "파트 컬러 색상",
    look_standard: "스탠다드",
    look_vivid: "비비드",
    look_positive: "포지티브 필름",
    about: "GRKit 정보",
    project: "프로젝트",
    adjustments: "파라미터",
    film: "필름 종류",
    follow_film: "필름 연동",
    exposure_preview: "노출 미리보기",
    utc_offset: "UTC 시차",
    focus: [
        "초점 설정",
        "저조도 AF",
        "AF-C 고속",
        "AF로 스냅",
        "스냅 거리",
        "기본",
        "근거리",
        "스냅 다이얼",
    ],
    turn: "전환",
    back: "뒤로",
    recipe_undo: "이전 설정으로 되돌리기",
    recipe_save: "설정 저장",
    recipe_saved: "저장됨: ",
    recipe_delete: ("", " 삭제?"),
    recipe_full: "가득 참. 레시피에서 Fn으로 삭제",
    recipe_missing: "효과가 설치되지 않음",
    recipe_name: "레시피",
    recipe_unsupported: "이 카메라에서 쓸 수 없음",
    recipe_no_grain: "입자감에는 입자감 모듈이 필요함",
    recipe_actions: ["이름 변경", "삭제"],
    recipe_apply: "적용",
    recipe_view: "보기",
    recipe_update: "업데이트",
    recipe_no_module: [
        "글로우에는 글로우 모듈이 필요함",
        "테두리에는 테두리 모듈이 필요함",
        "입자감에는 입자감 모듈이 필요함",
        "먼지와 스크래치에는 해당 모듈이 필요함",
    ],
    recipe_missing_mark: "효과 없음",
    develop_current: "현재 설정",
    recipe_state: ["기본값", "수정됨"],
    native_types: [
        "스탠다드",
        "비비드",
        "모노톤",
        "소프트 모노톤",
        "하드 모노톤",
        "하이 콘트라스트 흑백",
        "네거티브 필름",
        "포지티브 필름",
        "블리치 바이패스",
        "레트로",
        "HDR 톤",
        "크로스 프로세스",
        "시네마(옐로)",
        "시네마(그린)",
        "표준",
        "소프트",
        "하이 콘트라스트",
        "그레이니",
        "솔리드",
        "HDR톤",
        "솔라리제이션톤",
    ],
    update: ["업데이트", "설치", "GRKit ", " 설치를 진행할까요?"],
    wireless: [
        "사진 보내기",
        "전송 방식",
        "Wi-Fi 네트워크",
        "네트워크 지우기",
        "설정 안 함",
        "다시 검색",
        "연결 중",
        "완료",
        "실패",
        "검색 중",
        "전송 예약 없음",
        "비밀번호 오류",
        "네트워크 없음",
        "LocalSend 열기",
        "기기 선택 필요",
        "거절됨",
        "기기에서 수락",
        "설치 안 됨",
        "휴대폰이 사용 중",
        "무선 LAN을 켤 수 없습니다",
        "AirDrop을 모든 사람으로",
        "중지",
        "보내는 중 #/@",
        "#장 보냄",
        "전송을 중지할까요?",
        "기기 선택(#장)",
        "#장(@분)",
        "보내는 중 #%",
        "Wi-Fi 비밀번호를 입력하세요",
        "보내기",
        "JPEG 보내기",
        "RAW 보내기",
    ],
};

const SPANISH: Words = Words {
    separator: ": ",
    image_control: "Film Look",
    version: "Versión",
    off: "Off",
    modules: "Módulos",
    not_loaded: "No cargados",
    restart: "Reiniciar para aplicar",
    safe_mode: "Modo seguro",
    enable: "Activar",
    on: "On",
    enable_grkit: "Activar GRKit",
    enable_at_start: "Activar al iniciar",
    keep_last: "Anterior",
    mode_dial: "Dial de modo",
    dial_save: "Guardar ajustes actuales",
    dial_overwrite: ("¿Sobrescribir ", "?"),
    grkit_settings: "Ajustes de GRKit",
    distance_unit: "Unidad de distancia",
    meters: "Metros",
    feet: "Pies",
    uncropped_raw: "RAW sin recortar",
    battery_simple: "Batería en info. simple",
    display_settings: "Ajustes de pantalla",
    shutdown_settings: "Pantalla de apagado",
    shooting_settings: "Ajustes de toma",
    shutdown_screen: "Imagen personalizada",
    shutdown_text: "Mostrar texto",
    playback_info: "Iconos efecto reproduc.",
    battery_percent: "Porcentaje de batería",
    adj_order: "Orden de ADJ",
    adj_pins: ["Arriba 1", "Arriba 2", "Arriba 3", "Arriba 4"],
    adj_hidden: "Oculto",
    options: "Opciones",
    order: "Orden",
    keep_color: "Conservar color",
    keep_look: "Base de color",
    look_standard: "Estándar",
    look_vivid: "Intenso",
    look_positive: "Película positiva",
    about: "Acerca de GRKit",
    project: "Proyecto",
    adjustments: "Parámetros",
    film: "Película",
    follow_film: "Seguir película",
    exposure_preview: "Previsualizar exposición",
    utc_offset: "Desfase UTC",
    focus: [
        "Ajustes de enfoque",
        "AF con poca luz",
        "AF-C rápido",
        "AF a Snap",
        "Distancias Snap",
        "Nativas",
        "Cercanas",
        "Dial Snap",
    ],
    turn: "",
    back: "Atrás",
    recipe_undo: "Restaurar ajustes previos",
    recipe_save: "Guardar ajustes",
    recipe_saved: "Guardado: ",
    recipe_delete: ("¿Borrar ", "?"),
    recipe_full: "Lleno. Fn borra una receta",
    recipe_missing: "Efecto no instalado",
    recipe_name: "Receta",
    recipe_unsupported: "No disponible en esta cámara",
    recipe_no_grain: "Grano requiere el módulo Grano",
    recipe_actions: ["Renombrar", "Borrar"],
    recipe_apply: "Aplicar",
    recipe_view: "Ver",
    recipe_update: "Actualizar",
    recipe_no_module: [
        "Glow requiere el módulo Glow",
        "Borde requiere el módulo Borde",
        "Grano requiere el módulo Grano",
        "Falta el módulo Polvo y rayas",
    ],
    recipe_missing_mark: "falta el efecto",
    develop_current: "Ajustes actuales",
    recipe_state: ["Predeterminado", "modificado"],
    native_types: [
        "Estándar",
        "Intenso",
        "Monótono",
        "Monótono suave",
        "Monótono fuerte",
        "B&N alto contraste",
        "Película negativa",
        "Película positiva",
        "Desaturación color",
        "Retro",
        "Tono HDR",
        "Proceso cruzado",
        "Cine (amarillo)",
        "Cine (verde)",
        "Estándar",
        "Contraste suave",
        "Alto contraste",
        "Granuloso",
        "Liso",
        "Tono HDR",
        "Efecto solarizado",
    ],
    update: ["Actualizar", "Instalar", "¿Instalar GRKit ", "?"],
    wireless: [
        "Enviar fotos",
        "Enviar con",
        "Red Wi-Fi",
        "Olvidar red",
        "Sin definir",
        "Buscar otra vez",
        "Conectando",
        "Listo",
        "Error",
        "Buscando",
        "Sin reservas",
        "Contraseña mala",
        "Red no encontrada",
        "Abra LocalSend",
        "Elija dispositivo",
        "Rechazado",
        "Acepte en el otro",
        "No instalado",
        "Móvil usa cámara",
        "No se activó la LAN inalámbrica",
        "AirDrop: Todos",
        "Detener",
        "Enviando #/@",
        "# enviadas",
        "¿Detener el envío?",
        "Elija dispositivo (#)",
        "# (@ min)",
        "Enviando #%",
        "Escriba la contraseña Wi-Fi",
        "Enviar",
        "Enviar JPG",
        "Enviar RAW",
    ],
};

/// The text between a page title and its value in a root row summary, such
/// as "Guides: Thirds".
pub fn separator(language: Language) -> &'static str {
    words(language).separator
}

fn words(language: Language) -> &'static Words {
    match language {
        Language::English => &ENGLISH,
        Language::SimplifiedChinese => &SIMPLIFIED_CHINESE,
        Language::TraditionalChinese => &TRADITIONAL_CHINESE,
        Language::Japanese => &JAPANESE,
        Language::Korean => &KOREAN,
        Language::Spanish => &SPANISH,
    }
}

/// A run of consecutive string IDs. `runtime/abi.h` defines `TEXT_<name>` as
/// the first ID of each run.
pub struct Run {
    pub name: &'static str,
    pub count: usize,
    pub doc: &'static str,
}

const fn run(name: &'static str, count: usize, doc: &'static str) -> Run {
    Run { name, count, doc }
}

/// The string IDs in table order.
pub const RUNS: &[Run] = &[
    run("OFF", 1, ""),
    run("IMAGE_OFF_SUMMARY", 1, ""),
    run(
        "IMAGE_PREFIX",
        1,
        "The Image Control summary before an effect name, for the installer.",
    ),
    run("VERSION", 1, "The About row: the GRKit version."),
    run(
        "MODULES_SUMMARY",
        2,
        "The Modules root row: as usual, and in safe mode.",
    ),
    run(
        "ENABLE",
        1,
        "The settings row that turns a module or an effect on or off.",
    ),
    run("ON", 1, ""),
    run("SAFE_MODE", 1, "The GRKit row of MENU in safe mode."),
    run(
        "RESTART",
        1,
        "The GRKit row of MENU after a change for the next start.",
    ),
    run(
        "ADJUSTMENTS",
        1,
        "The Image Control settings row that opens the Fn adjustments.",
    ),
    run(
        "ADJ",
        6,
        "The ADJ Order row of GRKit Settings, then the places of its value pages: the entries 1 to 4 of the ADJ toolbar before GRKit, and Hidden.",
    ),
    run(
        "OPTIONS",
        1,
        "The settings row that lists the options of a module page.",
    ),
    run(
        "ABOUT",
        5,
        "About GRKit: the title, the Version row and its value, the Project row and its value.",
    ),
    run(
        "FILM",
        1,
        "The Film Look settings row that selects the effect.",
    ),
    run(
        "GUIDE",
        2,
        "The guides of an options value page: OK turns an option on or off, MENU goes back.",
    ),
    run(
        "SWITCH",
        3,
        "The switch that stops each module at once: its ADJ summary while on, and while off, then its MENU row.",
    ),
    run(
        "SEPARATOR",
        1,
        "Between a group title and its value in the ADJ root summary.",
    ),
    run(
        "RECIPE",
        20,
        "The page of recipes: the Undo and Save rows, the text before a saved name, \
         the text before and after the name to delete, the message when the recipes are \
         full, the text of a missing effect, the name of a recipe without a look, the \
         message of a value that the camera does not have, \
         the message of an apply whose Grain has no effect, then the two buttons of Fn on a camera recipe: Rename and Delete, then the \
         mark after the name of a recipe whose effect is not installed, the Apply, View, and Update rows \
         of the Recipes page of MENU, and the message of an apply that left out the settings of a \
         module that is not loaded, for each module of the recipe settings.",
    ),
    run(
        "NATIVE_TYPE",
        21,
        "The names of the native Image Control types, in the order of runtime/native.h.",
    ),
    run(
        "START",
        2,
        "Enable at Start, which decides the switch at each start: its MENU row, then its \
         Keep Last value. Its On and Off are TEXT_ON and TEXT_OFF.",
    ),
    run(
        "DIAL",
        4,
        "The Mode Dial row of GRKit Settings in MENU, then Save Current Settings, the \
         action of a user mode, then the text before and after the name of a user \
         mode in the confirm before Save Current Settings overwrites its native slot.",
    ),
    run(
        "UNIT",
        4,
        "GRKit Settings, the MENU row and the title of the settings page of the core, \
         then its Distance Unit row and the values Meters and Feet.",
    ),
    run(
        "ORDER",
        1,
        "The settings row that orders the options of a module page.",
    ),
    run(
        "KEEP_COLOR",
        1,
        "The Partial Color row of the parameter page of a monochrome effect, in the \
         place of the native Filter Effect row.",
    ),
    run(
        "KEEP_LOOK",
        4,
        "The Partial Color Base row of Shooting Settings, then its values Standard, \
         Vivid, and Positive Film: the look whose colors a kept color has.",
    ),
    run(
        "RAW",
        1,
        "The Uncropped RAW row of GRKit Settings. Its On and Off are TEXT_ON and \
         TEXT_OFF.",
    ),
    run(
        "BATTERY",
        1,
        "The Simplified Info. Battery row of Display Settings. Its values are TEXT_OFF and TEXT_ON.",
    ),
    run(
        "DISPLAY",
        3,
        "The rows of the groups of GRKit Settings and the titles of their pages: Display \
         Settings, Shooting Settings, then Shutdown Screen.",
    ),
    run(
        "GOODBYE",
        2,
        "The Custom Picture row of Shutdown Screen, then its Show Text \
         row. The values of both are TEXT_OFF and TEXT_ON.",
    ),
    run(
        "PLAYBACK_INFO",
        1,
        "The Effect Icons in Playback row of Display Settings. Its values are TEXT_OFF and \
         TEXT_ON.",
    ),
    run(
        "BATTERY_PERCENT",
        1,
        "The Battery Percentage row of Display Settings. Its values are TEXT_OFF and TEXT_ON.",
    ),
    run(
        "FOLLOW_FILM",
        1,
        "The Follow Film row of Film Look. Its values are TEXT_OFF and TEXT_ON.",
    ),
    run(
        "EXPOSURE_PREVIEW",
        1,
        "The Exposure Preview row of Shooting Settings. Its values are TEXT_OFF and TEXT_ON.",
    ),
    run(
        "FOCUS",
        8,
        "The Focus Settings row of GRKit Settings and the title of its page, its \
         rows Low-Light AF, AF-C Fast, AF to Snap, and Snap Distances, then the \
         values Native and Near of Snap Distances, then the row Snap Dial.",
    ),
    run(
        "UPDATE",
        4,
        "The GRKit Settings row of an update over Wi-Fi that waits for its \
         confirmation, then its value Install, then the text of its \
         confirm before and after the version.",
    ),
    run(
        "UTC_OFFSET",
        1,
        "The UTC Offset row of Shooting Settings. Its values are TEXT_OFF and \
         the offsets, which the core writes (runtime/manage.h).",
    ),
    run(
        "WIRELESS",
        32,
        "The rows of the Wireless Transfer page (runtime/wireless.h): Send Photos, \
         Send With, and Wi-Fi Network, then the values Forget Network, Not Set, Search \
         Again, Connecting, Done, Failed, Searching, and None Reserved, then a text \
         for each GRKIT_WIRELESS_DETAIL_*, then the texts of the boxes, of the OK \
         guide, of the title, of the number of the photos, of the password, and of the options in \
         playback, in the order of its enum.",
    ),
    run(
        "NOT_LOADED",
        1,
        "The MENU row that counts the module files that did not load, as GRKit \
         loads `MODULES_MAX` modules at most.",
    ),
    run(
        "DEVELOP_CURRENT",
        1,
        "The first row of Recipes in a RAW development whose settings match no row.",
    ),
    run(
        "RECIPE_STATE",
        2,
        "The recipe page: the row that resets the look, and the mark of a recipe \
         with changed settings.",
    ),
];

/// The first string ID of each run, in table order.
pub fn ids() -> impl Iterator<Item = (&'static Run, usize)> {
    RUNS.iter().scan(0, |next, run| {
        let id = *next;
        *next += run.count;
        Some((run, id))
    })
}

/// The first string ID of a run.
fn id(name: &str) -> usize {
    ids()
        .find(|(run, _)| run.name == name)
        .map(|(_, id)| id)
        .expect("a menu text run")
}

/// The strings of one run in one language. `version` is the GRKit version.
fn run_strings(w: &Words, name: &str, version: &str) -> Vec<String> {
    let summary = |module: &str, value: &str| format!("{module}{}{value}", w.separator);
    let words = |values: &[&str]| values.iter().map(|value| value.to_string()).collect();
    match name {
        "OFF" => words(&[w.off]),
        "IMAGE_OFF_SUMMARY" => vec![summary(w.image_control, w.off)],
        "IMAGE_PREFIX" => vec![format!("{}{}", w.image_control, w.separator)],
        "VERSION" => vec![format!("{} {version}", w.version)],
        "MODULES_SUMMARY" => vec![w.modules.to_string(), summary(w.modules, w.safe_mode)],
        "ENABLE" => words(&[w.enable]),
        "ON" => words(&[w.on]),
        "SAFE_MODE" => words(&[w.safe_mode]),
        "RESTART" => words(&[w.restart]),
        "ADJUSTMENTS" => words(&[w.adjustments]),
        "ADJ" => [w.adj_order]
            .iter()
            .chain(&w.adj_pins)
            .chain([&w.adj_hidden])
            .map(|word| word.to_string())
            .collect(),
        "OPTIONS" => words(&[w.options]),
        "ABOUT" => vec![
            w.about.to_string(),
            w.version.to_string(),
            version.to_string(),
            w.project.to_string(),
            PROJECT.to_string(),
        ],
        "FILM" => words(&[w.film]),
        "GUIDE" => words(&[w.turn, w.back]),
        "SWITCH" => vec![
            summary(w.enable, w.on),
            summary(w.enable, w.off),
            w.enable_grkit.into(),
        ],
        "SEPARATOR" => vec![w.separator.into()],
        "RECIPE" => words(&[
            w.recipe_undo,
            w.recipe_save,
            w.recipe_saved,
            w.recipe_delete.0,
            w.recipe_delete.1,
            w.recipe_full,
            w.recipe_missing,
            w.recipe_name,
            w.recipe_unsupported,
            w.recipe_no_grain,
        ])
        .into_iter()
        .chain(words(&w.recipe_actions))
        .chain(words(&[
            w.recipe_missing_mark,
            w.recipe_apply,
            w.recipe_view,
            w.recipe_update,
        ]))
        .chain(words(&w.recipe_no_module))
        .collect(),
        "NATIVE_TYPE" => words(&w.native_types),
        "START" => words(&[w.enable_at_start, w.keep_last]),
        "DIAL" => words(&[
            w.mode_dial,
            w.dial_save,
            w.dial_overwrite.0,
            w.dial_overwrite.1,
        ]),
        "UNIT" => words(&[w.grkit_settings, w.distance_unit, w.meters, w.feet]),
        "ORDER" => words(&[w.order]),
        "KEEP_COLOR" => words(&[w.keep_color]),
        "KEEP_LOOK" => words(&[w.keep_look, w.look_standard, w.look_vivid, w.look_positive]),
        "RAW" => words(&[w.uncropped_raw]),
        "BATTERY" => words(&[w.battery_simple]),
        "DISPLAY" => words(&[w.display_settings, w.shooting_settings, w.shutdown_settings]),
        "GOODBYE" => words(&[w.shutdown_screen, w.shutdown_text]),
        "PLAYBACK_INFO" => words(&[w.playback_info]),
        "BATTERY_PERCENT" => words(&[w.battery_percent]),
        "FOLLOW_FILM" => words(&[w.follow_film]),
        "EXPOSURE_PREVIEW" => words(&[w.exposure_preview]),
        "FOCUS" => words(&w.focus),
        "UPDATE" => words(&w.update),
        "UTC_OFFSET" => words(&[w.utc_offset]),
        "WIRELESS" => words(&w.wireless),
        "NOT_LOADED" => words(&[w.not_loaded]),
        "DEVELOP_CURRENT" => words(&[w.develop_current]),
        "RECIPE_STATE" => words(&w.recipe_state),
        _ => unreachable!("Unknown menu text run {name}"),
    }
}

/// The camera names of the native Image Control types in a language, in the
/// order of `native::TYPES`.
pub fn native_type_names(language: Language) -> &'static [&'static str; 21] {
    &words(language).native_types
}

/// The strings of one language in the ID order of `runtime/abi.h`. `version`
/// is the GRKit version that the About row shows.
pub fn strings(language: Language, version: &str) -> Vec<String> {
    let w = words(language);
    RUNS.iter()
        .flat_map(|run| run_strings(w, run.name, version))
        .collect()
}

fn units(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

/// The label table: for each language, `STRINGS` u16 byte offsets from the
/// table start, then the NUL-terminated UTF-16LE strings. `version` is the
/// GRKit version that the About row shows.
pub fn table(version: &str) -> Result<Vec<u8>> {
    ensure!(
        !version.is_empty() && version.bytes().all(|byte| byte.is_ascii_graphic()),
        "The version {version:?} is not printable ASCII"
    );
    let languages = Language::ALL;
    let mut offsets = Vec::new();
    let mut strings_area: Vec<u16> = Vec::new();
    let strings_start = languages.len() * STRINGS * 2;
    for language in languages {
        let list = strings(language, version);
        ensure!(
            list.len() == STRINGS,
            "Menu text has {} strings",
            list.len()
        );
        for text in &list {
            if let Some(c) = text.lines().find_map(|line| language.undrawable(line)) {
                bail!("The camera cannot draw {c:?} of the menu text {text:?}");
            }
            let encoded = units(text);
            let most = if text.contains('\n') {
                BOX_UNITS
            } else {
                SUMMARY_UNITS
            };
            ensure!(encoded.len() < most, "Menu text is too long: {text:?}");
            let offset = strings_start + strings_area.len() * 2;
            offsets.push(u16::try_from(offset)?);
            strings_area.extend(encoded);
            strings_area.push(0);
        }
        let prefix = units(&list[id("IMAGE_PREFIX")]).len();
        ensure!(
            prefix + NAME_UNITS < SUMMARY_UNITS,
            "The Image Control prefix leaves no room for an effect name"
        );
    }
    let mut out: Vec<u8> = offsets.iter().flat_map(|v| v.to_le_bytes()).collect();
    out.extend(strings_area.iter().flat_map(|v| v.to_le_bytes()));
    ensure!(
        out.len() <= TEXT_SUMMARY,
        "Menu text table of {} bytes exceeds {TEXT_SUMMARY}",
        out.len()
    );
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VERSION: &str = "0.0.0";

    /// The table holds the version twice for each language.
    #[test]
    fn a_longer_version_fits() {
        assert!(table("10.10.10-rc.10").is_ok());
    }

    #[test]
    fn the_table_fits_and_points_at_each_string() {
        let table = table(VERSION).unwrap();
        for (index, language) in Language::ALL.into_iter().enumerate() {
            for (id, expected) in strings(language, VERSION).iter().enumerate() {
                let at = index * STRINGS + id;
                let offset = u16::from_le_bytes([table[at * 2], table[at * 2 + 1]]) as usize;
                let read: Vec<u16> = table[offset..]
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
                    .take_while(|unit| *unit != 0)
                    .collect();
                assert_eq!(String::from_utf16(&read).unwrap(), *expected);
            }
        }
    }

    #[test]
    fn each_run_has_its_declared_number_of_strings() {
        for language in Language::ALL {
            for run in RUNS {
                assert_eq!(
                    run_strings(words(language), run.name, VERSION).len(),
                    run.count,
                    "{} in {language:?}",
                    run.name
                );
            }
        }
        assert_eq!(RUNS.iter().map(|run| run.count).sum::<usize>(), STRINGS);
    }

    #[test]
    fn english_keeps_the_menu_text_of_earlier_builds() {
        let english = strings(Language::English, VERSION);
        assert_eq!(english[id("OFF")], "Off");
        assert_eq!(english[id("IMAGE_OFF_SUMMARY")], "Film Look: Off");
        assert_eq!(english[id("IMAGE_PREFIX")], "Film Look: ");
        assert_eq!(english[id("SEPARATOR")], ": ");
        assert_eq!(
            strings(Language::SimplifiedChinese, VERSION)[id("SEPARATOR")],
            "："
        );
    }

    #[test]
    fn the_switch_summary_gives_its_value_in_each_language() {
        for language in Language::ALL {
            let w = words(language);
            let list = strings(language, VERSION);
            assert_eq!(
                list[id("SWITCH")],
                format!("{}{}{}", w.enable, w.separator, w.on)
            );
            assert_eq!(
                list[id("SWITCH") + 1],
                format!("{}{}{}", w.enable, w.separator, w.off)
            );
            assert!(list[id("SWITCH") + 2].contains("GRKit"));
        }
    }

    /// Enable at Start shows the On and Off of the switch, so only its row
    /// and Keep Last are new texts.
    #[test]
    fn enable_at_start_has_its_row_and_keep_last_in_each_language() {
        let expected = [
            (Language::English, "Enable at Start", "Keep Last"),
            (Language::SimplifiedChinese, "开机启用", "保持上次"),
            (Language::TraditionalChinese, "開機啟用", "保持上次"),
            (Language::Japanese, "起動時に有効", "前回のまま"),
            (Language::Korean, "시작 시 사용", "이전 상태"),
        ];
        for (language, row, keep) in expected {
            let list = strings(language, VERSION);
            assert_eq!(list[id("START")], row);
            assert_eq!(list[id("START") + 1], keep);
            assert_eq!(language.undrawable(row), None);
            assert_eq!(language.undrawable(keep), None);
        }
        assert!(strings(Language::English, VERSION)[id("START")..]
            .iter()
            .all(|text| text.is_ascii()));
    }

    /// Simplified Info. Battery is a row of Display Settings, which the camera
    /// can draw in each language. The texts follow the native names of the
    /// simple information display.
    #[test]
    fn battery_in_simple_display_has_its_row_in_each_language() {
        let expected = [
            (Language::English, "Simplified Info. Battery"),
            (Language::SimplifiedChinese, "简单信息电量"),
            (Language::TraditionalChinese, "簡單資訊電量"),
            (Language::Japanese, "簡易情報の電池"),
            (Language::Korean, "간이 정보 배터리"),
        ];
        for (language, text) in expected {
            assert_eq!(strings(language, VERSION)[id("BATTERY")], text);
            assert_eq!(language.undrawable(text), None);
        }
    }

    /// Custom Picture and Show Text are the rows of Shutdown Screen, which
    /// the camera can draw in each language.
    #[test]
    fn the_shutdown_screen_has_its_rows_in_each_language() {
        let expected = [
            (Language::English, ["Custom Picture", "Show Text"]),
            (Language::SimplifiedChinese, ["自定义图片", "显示文字"]),
            (Language::TraditionalChinese, ["自訂圖片", "顯示文字"]),
            (Language::Japanese, ["カスタム画像", "文字を表示"]),
            (Language::Korean, ["사용자 지정 이미지", "텍스트 표시"]),
        ];
        for (language, texts) in expected {
            for (i, text) in texts.into_iter().enumerate() {
                assert_eq!(strings(language, VERSION)[id("GOODBYE") + i], text);
                assert_eq!(language.undrawable(text), None);
            }
        }
    }

    /// Effect Icons in Playback is a row of Display Settings, which the camera
    /// can draw in each language.
    #[test]
    fn the_playback_info_has_its_row_in_each_language() {
        let expected = [
            (Language::English, "Effect Icons in Playback"),
            (Language::SimplifiedChinese, "重播效果图标"),
            (Language::TraditionalChinese, "播放效果圖示"),
            (Language::Japanese, "再生時の効果アイコン"),
            (Language::Korean, "재생 효과 아이콘"),
        ];
        for (language, text) in expected {
            assert_eq!(strings(language, VERSION)[id("PLAYBACK_INFO")], text);
            assert_eq!(language.undrawable(text), None);
        }
    }

    /// Battery Percentage is a row of Display Settings, which the camera can
    /// draw in each language.
    #[test]
    fn the_battery_percentage_has_its_row_in_each_language() {
        for language in [
            Language::English,
            Language::SimplifiedChinese,
            Language::TraditionalChinese,
            Language::Japanese,
            Language::Korean,
        ] {
            let text = &strings(language, VERSION)[id("BATTERY_PERCENT")];
            assert!(!text.is_empty());
            assert_eq!(language.undrawable(text), None);
        }
    }

    /// The groups of GRKit Settings are its rows and the titles of their
    /// pages; Display Settings and Shooting Settings take the words of the
    /// camera menu.
    #[test]
    fn the_groups_of_grkit_settings_have_their_rows_in_each_language() {
        let expected = [
            (
                Language::English,
                ["Display Settings", "Shooting Settings", "Shutdown Screen"],
            ),
            (
                Language::SimplifiedChinese,
                ["显示设置", "拍摄设置", "关机画面"],
            ),
            (
                Language::TraditionalChinese,
                ["顯示設定", "拍攝設定", "關機畫面"],
            ),
            (Language::Japanese, ["表示設定", "撮影設定", "終了画面"]),
            (Language::Korean, ["표시 설정", "촬영 설정", "종료 화면"]),
        ];
        for (language, texts) in expected {
            for (i, text) in texts.into_iter().enumerate() {
                assert_eq!(strings(language, VERSION)[id("DISPLAY") + i], text);
                assert_eq!(language.undrawable(text), None);
            }
        }
    }

    /// GRKit Settings holds Enable at Start and Distance Unit, whose
    /// values are Meters and Feet.
    #[test]
    fn grkit_settings_has_its_rows_and_units_in_each_language() {
        let expected = [
            (
                Language::English,
                ["GRKit Settings", "Distance Unit", "Meters", "Feet"],
            ),
            (
                Language::SimplifiedChinese,
                ["GRKit 设置", "距离单位", "米", "英尺"],
            ),
            (
                Language::TraditionalChinese,
                ["GRKit 設定", "距離單位", "公尺", "英尺"],
            ),
            (
                Language::Japanese,
                ["GRKit 設定", "距離の単位", "メートル", "フィート"],
            ),
            (
                Language::Korean,
                ["GRKit 설정", "거리 단위", "미터", "피트"],
            ),
        ];
        for (language, texts) in expected {
            let list = strings(language, VERSION);
            for (i, text) in texts.iter().enumerate() {
                assert_eq!(list[id("UNIT") + i], *text);
                assert_eq!(language.undrawable(text), None);
            }
        }
    }

    /// The Mode Dial page names the positions as the dial does, the same in
    /// each language, and its On and Off are those of the switch, so only its
    /// row, Save Current Settings, and the confirm of an overwrite of a native
    /// slot are new texts.
    #[test]
    fn the_mode_dial_has_its_row_and_values_in_each_language() {
        let expected = [
            (
                Language::English,
                ["Mode Dial", "Save Current Settings", "Overwrite ", "?"],
            ),
            (
                Language::SimplifiedChinese,
                ["模式转盘", "保存当前设置", "覆盖", "？"],
            ),
            (
                Language::TraditionalChinese,
                ["模式轉盤", "儲存目前設定", "覆蓋", "？"],
            ),
            (
                Language::Japanese,
                [
                    "モードダイヤル",
                    "現在の設定を保存",
                    "",
                    "に上書きしますか?",
                ],
            ),
            (
                Language::Korean,
                ["모드 다이얼", "현재 설정 저장", "", " 덮어쓰기?"],
            ),
        ];
        for (language, texts) in expected {
            let list = strings(language, VERSION);
            for (k, text) in texts.iter().enumerate() {
                assert_eq!(list[id("DIAL") + k], *text);
                assert_eq!(language.undrawable(text), None);
            }
        }
        assert!(strings(Language::English, VERSION)[id("DIAL")..]
            .iter()
            .all(|text| text.is_ascii()));
    }

    #[test]
    fn the_about_row_shows_the_version_in_each_language() {
        assert_eq!(
            strings(Language::English, "1.2.3")[id("VERSION")],
            "Version 1.2.3"
        );
        assert_eq!(
            strings(Language::SimplifiedChinese, "1.2.3")[id("VERSION")],
            "版本 1.2.3"
        );
        assert_eq!(
            strings(Language::TraditionalChinese, "1.2.3")[id("VERSION")],
            "版本 1.2.3"
        );
        assert_eq!(
            strings(Language::Japanese, "1.2.3")[id("VERSION")],
            "バージョン 1.2.3"
        );
    }

    #[test]
    fn the_table_rejects_a_version_that_the_menu_cannot_show() {
        assert!(table("").is_err());
        assert!(table("1.0 beta").is_err());
        assert!(table("1.0.0-测试").is_err());
        assert!(table(&"9".repeat(SUMMARY_UNITS)).is_err());
    }
}
