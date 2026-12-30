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
      en: 'The GRKit tab of MENU.',
      'zh-Hans': 'MENU 的 GRKit 标签页。',
      'zh-Hant': 'MENU 的 GRKit 分頁。',
      ja: 'MENU の GRKit タブ。',
      ko: 'MENU의 GRKit 탭.',
      es: 'La pestaña GRKit de MENU.',
      th: 'แท็บ GRKit ของ MENU',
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
      en: 'RAW development shows the GRK row at the top of the list.',
      'zh-Hans': 'RAW 处理列表第一行是 GRK。',
      'zh-Hant': 'RAW 處理清單第一列是 GRK。',
      ja: 'RAW 現像の一覧の先頭に GRK の行が表示されています。',
      ko: 'RAW 현상 목록 맨 위에 GRK 행이 표시되어 있습니다.',
      es: 'El revelado RAW muestra la fila GRK al principio de la lista.',
      th: 'หน้า RAW development แสดง GRK เป็นรายการแรก',
    },
  },
  grain: {
    alt: {
      en: 'Grain in ADJ. mode with Medium highlighted.',
      'zh-Hans': 'ADJ 模式下的颗粒感，选中了“中”。',
      'zh-Hant': 'ADJ 模式下的粒紋感，選取了「中」。',
      ja: 'ADJ モードの粒状感で「中」が選ばれています。',
      ko: 'ADJ 모드의 입자감에서 "중"이 선택되어 있습니다.',
      es: 'Grano en el modo ADJ, con Media seleccionada.',
      th: 'หน้า Grain ในโหมด ADJ โดยเลือก Medium ไว้',
    },
  },
  'grain-options': {
    alt: {
      en: 'The Fn page of Grain: Strength, Size, Style set to Print, and Show Icon.',
      'zh-Hans': '颗粒感的 Fn 页面，有强度、大小、风格和图标显示，风格设为相纸。',
      'zh-Hant': '粒紋感的 Fn 頁面，有強度、大小、風格和圖示顯示，風格設為相紙。',
      ja: '粒状感の Fn ページ。強度、サイズ、スタイル、アイコン表示が並び、スタイルはプリントです。',
      ko: '입자감 Fn 페이지에 강도, 크기, 스타일, 아이콘 표시가 있고 스타일은 인화로 설정되어 있습니다.',
      es: 'La página Fn de Grano: Intensidad, Tamaño, Estilo (en Copia en papel) y Mostrar icono.',
      th: 'หน้า Fn ของ Grain มี Strength, Size, Style (ตั้งเป็น Print) และ Show Icon',
    },
  },
  glow: {
    alt: {
      en: 'Glow in ADJ. mode, with Bloom and Halation.',
      'zh-Hans': 'ADJ 模式下的光晕，包含柔光和胶片光晕两项。',
      'zh-Hant': 'ADJ 模式下的光暈，包含柔光和底片光暈兩項。',
      ja: 'ADJ モードのグロー。ブルームとハレーションの 2 項目があります。',
      ko: 'ADJ 모드의 글로우에는 블룸과 헐레이션 두 항목이 있습니다.',
      es: 'Glow en el modo ADJ, con las opciones Bloom y Halation.',
      th: 'หน้า Glow ในโหมด ADJ มี Bloom และ Halation',
    },
  },
  'halation-options': {
    alt: {
      en: 'The Fn page of Halation: Strength, Color set to Scarlet, and Show Icon.',
      'zh-Hans': '胶片光晕的 Fn 页面，有强度、颜色和图标显示，颜色设为猩红色。',
      'zh-Hant': '底片光暈的 Fn 頁面，有強度、顏色和圖示顯示，顏色設為猩紅色。',
      ja: 'ハレーションの Fn ページ。強度、色、アイコン表示が並び、色はスカーレットです。',
      ko: '헐레이션 Fn 페이지에 강도, 색상, 아이콘 표시가 있고 색상은 주홍으로 설정되어 있습니다.',
      es: 'La página Fn de Halation: Intensidad, Color (en Escarlata) y Mostrar icono.',
      th: 'หน้า Fn ของ Halation มี Strength, Color (ตั้งเป็น Scarlet) และ Show Icon',
    },
  },
  'date-imprint': {
    alt: {
      en: 'Date Imprint in ADJ. mode with a date format highlighted.',
      'zh-Hans': 'ADJ 模式下的加印日期，选中了一种日期格式。',
      'zh-Hant': 'ADJ 模式下的加印日期，選取了一種日期格式。',
      ja: 'ADJ モードの日付入れ撮影。日付の形式を 1 つ選んでいます。',
      ko: 'ADJ 모드의 날짜 각인에서 날짜 서식 하나가 선택되어 있습니다.',
      es: 'Impresión de fecha en el modo ADJ, con un formato de fecha seleccionado.',
      th: 'หน้า Date Imprint ในโหมด ADJ โดยเลือกรูปแบบวันที่ไว้หนึ่งแบบ',
    },
  },
  border: {
    alt: {
      en: 'Border in ADJ. mode with Thin highlighted.',
      'zh-Hans': 'ADJ 模式下的边框，选中了“细”。',
      'zh-Hant': 'ADJ 模式下的邊框，選取了「細」。',
      ja: 'ADJ モードのボーダーで「細い」が選ばれています。',
      ko: 'ADJ 모드의 테두리에서 "얇게"가 선택되어 있습니다.',
      es: 'Borde en el modo ADJ, con Fino seleccionado.',
      th: 'หน้า Border ในโหมด ADJ โดยเลือก Thin ไว้',
    },
  },
  'screen-icons': {
    alt: {
      en: 'The shooting screen with the GRKit icons of a film look, Date Imprint, Glow, Border, and Grain.',
      'zh-Hans': '拍摄画面上的 GRKit 图标：胶片风格、加印日期、光晕、边框和颗粒感。',
      'zh-Hant': '拍攝畫面上的 GRKit 圖示：底片風格、加印日期、光暈、邊框和粒紋感。',
      ja: '撮影画面。フィルムルック、日付入れ撮影、グロー、ボーダー、粒状感の GRKit アイコンが表示されています。',
      ko: '촬영 화면에 필름 룩, 날짜 각인, 글로우, 테두리, 입자감의 GRKit 아이콘이 표시되어 있습니다.',
      es: 'La pantalla de disparo con los iconos de GRKit: look de película, Impresión de fecha, Glow, Borde y Grano.',
      th: 'หน้าจอถ่ายภาพแสดงไอคอน GRKit ของฟิล์มลุค Date Imprint, Glow, Border และ Grain',
    },
  },
  'playback-icons': {
    alt: {
      en: 'A photo in the playback mode, with the Effect Icons of its GRKit settings.',
      'zh-Hans': '重播模式下的照片信息页，显示这张照片用到的 GRKit 效果图标。',
      'zh-Hant': '重播模式下的照片資訊頁，顯示這張照片用到的 GRKit 效果圖示。',
      ja: '再生モードの情報ページ。この写真に使った GRKit の効果アイコンが表示されています。',
      ko: '재생 모드의 정보 페이지에 이 사진에 쓴 GRKit 효과 아이콘이 표시되어 있습니다.',
      es: 'Una foto en el modo de reproducción, con los iconos de los efectos de GRKit que usa.',
      th: 'หน้าข้อมูลภาพในโหมดเล่นภาพ แสดงไอคอนเอฟเฟกต์ GRKit ที่ใช้กับภาพนั้น',
    },
  },
  'transfer-menu': {
    alt: {
      en: 'A photo in playback with the menu of the Movie button on the right. File Transfer is highlighted.',
      'zh-Hans': '重播照片时，右侧显示影片按钮打开的菜单，“传输”处于高亮状态。',
      'zh-Hant': '重播照片時，右側顯示影片按鈕開啟的選單，「傳輸」處於反白狀態。',
      ja: '再生中の写真の右側に動画ボタンのメニューが表示され、「転送」が選ばれています。',
      ko: '재생 중인 사진 오른쪽에 동영상 버튼 메뉴가 표시되고 전송이 선택되어 있습니다.',
      es: 'Una foto en reproducción con el menú del botón de vídeo a la derecha y la transferencia de archivos resaltada.',
      th: 'รูปในโหมดเล่นภาพ มีเมนูของปุ่ม Movie อยู่ด้านขวา และไฮไลต์ File Transfer อยู่',
    },
  },
  'transfer-options': {
    alt: {
      en: 'File Transfer shows Cancel, Transfer 1 image, and Send.',
      'zh-Hans': '“传输”显示“取消”“传输1张影像”和“发送”。',
      'zh-Hant': '「傳輸」顯示「取消」、「傳輸1幅影像」和「傳送」。',
      ja: '「転送」に「キャンセル」「1画像転送」「送信」が表示されています。',
      ko: '전송에 취소, 화상 1개 전송, 보내기가 표시되어 있습니다.',
      es: 'La transferencia de archivos muestra Cancelar, Transferir 1 imagen y Enviar.',
      th: 'File Transfer แสดง Cancel, Transfer 1 image และ Send',
    },
  },
  'transfer-page': {
    alt: {
      en: 'The Wireless Transfer page shows two reserved photos in Send Photos, LocalSend, and the Wi-Fi network.',
      'zh-Hans': '“无线传输”页面显示“发送照片”有 2 张预约照片，下面是传输方式 LocalSend 和 Wi-Fi 网络。',
      'zh-Hant': '「無線傳輸」頁面顯示「傳送照片」有 2 張預約照片，下面是傳輸方式 LocalSend 和 Wi-Fi 網路。',
      ja: 'ワイヤレス転送の画面に、予約した写真 2 枚、送信方法の LocalSend、Wi-Fi ネットワークが表示されています。',
      ko: '무선 전송 화면에 예약한 사진 2장, 전송 방식 LocalSend, Wi-Fi 네트워크가 표시되어 있습니다.',
      es: 'La página Transferencia Wi-Fi muestra dos fotos reservadas en Enviar fotos, LocalSend y la red Wi-Fi.',
      th: 'หน้า Wireless Transfer แสดงรูปที่จองไว้ 2 รูปใน Send Photos, LocalSend และเครือข่าย Wi-Fi',
    },
  },
  'transfer-devices': {
    alt: {
      en: 'The Choose Device page lists Searching and a Mac mini, which is highlighted.',
      'zh-Hans': '“选择设备”页面列出“正在搜索”和一台处于高亮状态的 Mac mini。',
      'zh-Hant': '「選擇裝置」頁面列出「正在搜尋」和一台處於反白狀態的 Mac mini。',
      ja: '機器を選ぶ画面に「検索中」と Mac mini が並び、Mac mini が選ばれています。',
      ko: '기기를 고르는 화면에 검색 중 표시와 Mac mini가 있고 Mac mini가 선택되어 있습니다.',
      es: 'La página para elegir el dispositivo muestra la búsqueda y un Mac mini resaltado.',
      th: 'หน้าเลือกอุปกรณ์แสดงสถานะกำลังค้นหาและ Mac mini ที่ไฮไลต์อยู่',
    },
  },
  'transfer-sending': {
    alt: {
      en: 'The camera shows the photo that it sends and a progress bar.',
      'zh-Hans': '相机显示正在发送第几张照片和进度条。',
      'zh-Hant': '相機顯示正在傳送第幾張照片和進度列。',
      ja: '送信中の写真の番号と進行状況のバーが表示されています。',
      ko: '보내는 사진의 번호와 진행 막대가 표시되어 있습니다.',
      es: 'La cámara muestra qué foto envía y una barra de progreso.',
      th: 'กล้องแสดงลำดับรูปที่กำลังส่งและแถบความคืบหน้า',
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
