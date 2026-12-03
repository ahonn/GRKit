import { siteUrl } from '../catalog';
import type { Language } from '../i18n';
import modeset from '../../../resources/images/modeset.png';

/** The camera model that a screen shows, when the docs compare models. */
type ScreenModel = 'GR III' | 'GR IIIx' | 'GR IV';

interface ScreenText {
  model?: ScreenModel;
  alt: Readonly<Record<Language, string>>;
}

/** The camera screens of the docs: captures of each camera language in `public/docs-screens/`.
 * Thai uses the English captures: the camera menu has no Thai, so a Thai camera shows English. */
export const DOC_SCREENS = {
  modeset: {
    alt: {
      en: 'The Mode Set Command screen shows Script - Enable and Complete.',
      'zh-Hans': 'Mode Set Command 画面显示 Script - Enable 和 Complete。',
      'zh-Hant': 'Mode Set Command 畫面顯示 Script - Enable 和 Complete。',
      ja: 'Mode Set Command の画面に Script - Enable と Complete が表示されています。',
      ko: 'Mode Set Command 화면에 Script - Enable과 Complete가 표시되어 있습니다.',
      es: 'La pantalla Mode Set Command muestra Script - Enable y Complete.',
      th: 'หน้าจอ Mode Set Command แสดง Script - Enable และ Complete',
    },
  },
  'adj-grk': {
    model: 'GR III',
    alt: {
      en: 'The shooting screen shows GRKit at the top left, and ADJ. mode is open on GRK.',
      'zh-Hans': '拍摄画面左上方显示 GRKit，ADJ 模式停在 GRK。',
      'zh-Hant': '拍攝畫面左上方顯示 GRKit，ADJ 模式停在 GRK。',
      ja: '撮影画面の左上に GRKit が表示され、ADJ モードで GRK が選ばれています。',
      ko: '촬영 화면 왼쪽 위에 GRKit이 표시되고 ADJ 모드에서 GRK가 선택되어 있습니다.',
      es: 'La pantalla de disparo muestra GRKit arriba a la izquierda y el modo ADJ está en GRK.',
      th: 'หน้าจอถ่ายภาพแสดง GRKit ที่มุมซ้ายบนและเปิด ADJ. mode ไว้ที่รายการ GRK',
    },
  },
  'adj-grk-gr4': {
    model: 'GR IV',
    alt: {
      en: 'The GR IV shooting screen shows GRKit at the top left, and ADJ. mode is open on GRK.',
      'zh-Hans': 'GR IV 拍摄画面左上方显示 GRKit，ADJ 模式停在 GRK。',
      'zh-Hant': 'GR IV 拍攝畫面左上方顯示 GRKit，ADJ 模式停在 GRK。',
      ja: 'GR IV の撮影画面の左上に GRKit が表示され、ADJ モードで GRK が選ばれています。',
      ko: 'GR IV 촬영 화면 왼쪽 위에 GRKit이 표시되고 ADJ 모드에서 GRK가 선택되어 있습니다.',
      es: 'La pantalla de disparo de la GR IV muestra GRKit arriba a la izquierda y el modo ADJ está en GRK.',
      th: 'หน้าจอถ่ายภาพของ GR IV แสดง GRKit ที่มุมซ้ายบนและเปิด ADJ. mode ไว้ที่รายการ GRK',
    },
  },
  'film-look': {
    alt: {
      en: 'ADJ. mode lists the film looks, with one look highlighted.',
      'zh-Hans': 'ADJ 模式列出胶片风格，其中一项处于高亮状态。',
      'zh-Hant': 'ADJ 模式列出底片風格，其中一項處於反白狀態。',
      ja: 'ADJ モードにフィルムルックの一覧が表示され、1 つが選ばれています。',
      ko: 'ADJ 모드에 필름 룩 목록이 표시되고 하나가 선택되어 있습니다.',
      es: 'El modo ADJ muestra la lista de looks de película, con uno resaltado.',
      th: 'ADJ. mode แสดงรายการฟิล์มลุค โดยมีฟิล์มลุคหนึ่งไฮไลต์อยู่',
    },
  },
  'partial-color': {
    alt: {
      en: 'The Fn page of Tri-X 400 with Partial Color set to Y. The live view keeps the yellow car in color.',
      'zh-Hans': 'Tri-X 400 的 Fn 页面，局部色彩设为 Y。实时显示中只有黄色汽车保留颜色。',
      'zh-Hant': 'Tri-X 400 的 Fn 頁面，局部色彩設為 Y。即時顯示中只有黃色汽車保留顏色。',
      ja: 'Tri-X 400 の Fn ページで、パートカラーが Y になっています。ライブビューでは黄色い車だけに色が残っています。',
      ko: 'Tri-X 400의 Fn 페이지에서 파트 컬러가 Y로 설정되어 있습니다. 라이브 뷰에서 노란 자동차에만 색이 남아 있습니다.',
      es: 'La página Fn de Tri-X 400 con Conservar color en Y. La vista en directo conserva el color del coche amarillo.',
      th: 'หน้า Fn ของ Tri-X 400 แสดงว่า Partial Color ตั้งไว้ที่ Y และรถในภาพสดบนหน้าจอยังเป็นสีเหลือง',
    },
  },
  framing: {
    alt: {
      en: 'Framing in ADJ. mode with XPan highlighted. The live view shows the XPan frame.',
      'zh-Hans': 'ADJ 模式的画幅选中 XPan，实时显示中出现 XPan 取景框。',
      'zh-Hant': 'ADJ 模式的構圖比例選中 XPan，實時顯示中出現 XPan 取景框。',
      ja: 'ADJ モードのフレーミングで XPan が選ばれ、ライブビューに XPan の枠が表示されています。',
      ko: 'ADJ 모드의 프레이밍에서 XPan이 선택되고 라이브 뷰에 XPan 프레임이 표시되어 있습니다.',
      es: 'Framing en el modo ADJ con XPan resaltado. Live View muestra el encuadre XPan.',
      th: 'หน้า Framing ใน ADJ. mode มี XPan ไฮไลต์อยู่ และภาพสดบนหน้าจอแสดงกรอบ XPan',
    },
  },
  crop: {
    model: 'GR III',
    alt: {
      en: 'Crop in ADJ. mode with 50mm highlighted.',
      'zh-Hans': 'ADJ 模式的裁切选中 50mm。',
      'zh-Hant': 'ADJ 模式的裁切選中 50mm。',
      ja: 'ADJ モードのクロップで 50mm が選ばれています。',
      ko: 'ADJ 모드의 크롭에서 50mm가 선택되어 있습니다.',
      es: 'Crop en el modo ADJ con 50mm resaltado.',
      th: 'หน้า Crop ใน ADJ. mode มีตัวเลือก 50mm ไฮไลต์อยู่',
    },
  },
  'crop-gr3x': {
    model: 'GR IIIx',
    alt: {
      en: 'Crop in ADJ. mode on GR IIIx, with a GR IIIx focal length highlighted.',
      'zh-Hans': 'GR IIIx 的 ADJ 模式裁切选中一个 GR IIIx 焦距。',
      'zh-Hant': 'GR IIIx 的 ADJ 模式裁切選中一個 GR IIIx 焦距。',
      ja: 'GR IIIx の ADJ モードのクロップで GR IIIx の焦点距離が選ばれています。',
      ko: 'GR IIIx의 ADJ 모드 크롭에서 GR IIIx 초점 거리가 선택되어 있습니다.',
      es: 'Crop en el modo ADJ de la GR IIIx, con una distancia focal de la GR IIIx resaltada.',
      th: 'หน้า Crop ใน ADJ. mode ของ GR IIIx แสดงตัวเลือกทางยาวโฟกัสที่ไฮไลต์ไว้หนึ่งรายการ',
    },
  },
  recipes: {
    alt: {
      en: 'The Recipes page in ADJ. mode, with Save Settings.',
      'zh-Hans': 'ADJ 模式的配方页面，其中有保存设置。',
      'zh-Hant': 'ADJ 模式的配方頁面，其中有儲存設定。',
      ja: 'ADJ モードのレシピのページに「設定を保存」があります。',
      ko: 'ADJ 모드의 레시피 페이지에 설정 저장이 있습니다.',
      es: 'La página Recipes en el modo ADJ, con Save Settings.',
      th: 'หน้า Recipes ใน ADJ. mode แสดงตัวเลือก Save Settings',
    },
  },
  'menu-grkit': {
    alt: {
      en: 'The GRKit section of the Customize Settings menu.',
      'zh-Hans': '自定义设定菜单中的 GRKit 部分。',
      'zh-Hant': '自定義設定功能表中的 GRKit 部分。',
      ja: 'カスタマイズ設定メニューの GRKit セクション。',
      ko: '사용자 설정 메뉴의 GRKit 섹션.',
      es: 'La sección GRKit del menú de ajustes de personalización.',
      th: 'เมนู Customize Settings แสดงส่วน GRKit',
    },
  },
  'grkit-settings': {
    alt: {
      en: 'The GRKit Settings page in the menu.',
      'zh-Hans': '菜单中的 GRKit 设置页面。',
      'zh-Hant': '功能表中的 GRKit 設定頁面。',
      ja: 'メニューの GRKit 設定のページ。',
      ko: '메뉴의 GRKit 설정 페이지.',
      es: 'La página GRKit Settings del menú.',
      th: 'เมนูแสดงหน้า GRKit Settings',
    },
  },
  'mode-dial': {
    model: 'GR III',
    alt: {
      en: 'The Mode Dial page lists P, Av, Tv, M, and U1 to U3.',
      'zh-Hans': '模式转盘页面列出 P、Av、Tv、M 和 U1 到 U3。',
      'zh-Hant': '模式轉盤頁面列出 P、Av、Tv、M 和 U1 到 U3。',
      ja: 'モードダイヤルのページに P、Av、Tv、M、U1〜U3 が表示されています。',
      ko: '모드 다이얼 페이지에 P, Av, Tv, M, U1~U3가 표시되어 있습니다.',
      es: 'La página Mode Dial muestra P, Av, Tv, M y U1 a U3.',
      th: 'หน้า Mode Dial แสดงรายการ P, Av, Tv, M และ U1 ถึง U3',
    },
  },
  'mode-dial-gr4': {
    model: 'GR IV',
    alt: {
      en: 'The GR IV Mode Dial page also lists Sn.',
      'zh-Hans': 'GR IV 的模式转盘页面还列出 Sn。',
      'zh-Hant': 'GR IV 的模式轉盤頁面還列出 Sn。',
      ja: 'GR IV のモードダイヤルのページには Sn も表示されています。',
      ko: 'GR IV의 모드 다이얼 페이지에는 Sn도 표시되어 있습니다.',
      es: 'La página Mode Dial de la GR IV muestra también Sn.',
      th: 'หน้า Mode Dial ของ GR IV มี Sn อยู่ในรายการด้วย',
    },
  },
  'raw-dev': {
    alt: {
      en: 'RAW development shows the GRK row at the end of the list.',
      'zh-Hans': 'RAW 处理列表末尾显示 GRK 行。',
      'zh-Hant': 'RAW 處理清單最後顯示 GRK 列。',
      ja: 'RAW 現像の一覧の最後に GRK の行が表示されています。',
      ko: 'RAW 현상 목록 끝에 GRK 행이 표시되어 있습니다.',
      es: 'El revelado RAW muestra la fila GRK al final de la lista.',
      th: 'หน้า RAW development แสดง GRK เป็นรายการสุดท้าย',
    },
  },
} as const satisfies Readonly<Record<string, ScreenText>>;

export type DocScreen = keyof typeof DOC_SCREENS;

/** The address of a camera screen in the camera language of the page. */
export function screenUrl(screen: DocScreen, language: Language): string {
  return screen === 'modeset' ? modeset : siteUrl(`docs-screens/${screen}.${language === 'th' ? 'en' : language}.jpg`);
}

/** The model of a screen, for its caption. */
export function screenModel(screen: DocScreen): ScreenModel | undefined {
  return (DOC_SCREENS[screen] as ScreenText).model;
}
