// The text of the film look and recipe pages (`/looks/` and `/recipes/`). It is apart from
// i18n.ts, so the other pages do not load it. What each look is and what it is like are in i18n.ts
// (`looks` and `lookHints`), which the installer shows too.
import type { EffectGroup } from './effectGroups';
import { LOOKS } from './generated/looks';
import { STRINGS, type Language } from './i18n';
import { pagePath } from './languagePage';
import type { LookSitePage } from './lookPages';
import { LOOK_SOURCES, lookPageContent, type Look } from './looks';
import type { Preset } from './recipes';
import { RECIPE_STRINGS } from './recipeStrings';

interface LookStrings {
  looks: {
    title: (count: number) => string;
    description: (count: number) => string;
    heading: string;
    lead: (count: number) => string;
  };
  groups: Readonly<Record<EffectGroup, string>>;
  look: {
    /** The page title and the heading, with the name of the look. */
    title: (name: string) => string;
    heading: (name: string) => string;
    /** The end of the page description, after the hint of the look. */
    description: string;
    about: string;
    film: string;
    maker: string;
    type: string;
    speed: string;
    speedValue: (iso: number, ei: number | null) => string;
    basis: string;
    /** For a look that follows a rendering of the film in a collection. */
    basisSource: (film: string, source: string) => string;
    followTitle: string;
    follow: (speed: string, slide: boolean, scarlet: boolean) => string;
    followNone: string;
    monoTitle: string;
    mono: string;
    monoLink: string;
    recipes: string;
    similar: string;
    similarNote: string;
    use: string;
    useText: string;
    docs: string;
    disclaimer: (maker: string) => string;
  };
  recipes: { title: string; description: string; heading: string; lead: string; docs: string };
  recipe: {
    title: (name: string, cameras: string) => string;
    heading: (name: string) => string;
    /** The end of the page description, after the text of the recipe. */
    description: (cameras: string) => string;
    settings: (camera: string) => string;
    look: string;
    use: string;
    useText: string;
    /** For a recipe of another author. */
    credit: (author: string) => string;
  };
  /** The cameras of a recipe for both camera lines, and of a recipe for the GR III line. */
  allCameras: string;
  gr3Cameras: string;
}

export const LOOK_STRINGS: Readonly<Record<Language, LookStrings>> = {
  en: {
    looks: {
      title: (count) => `${count} film looks for RICOH GR III, IIIx, and IV`,
      description: (count) =>
        `Compare ${count} film looks for RICOH GR on the same photo: Portra, Gold, Velvia, Kodachrome, Vision3, Tri-X, and more.`,
      heading: 'Film looks',
      lead: (count) =>
        `GRKit adds ${count} film looks to a RICOH GR III, IIIx, or IV. The camera applies the look you choose to its JPEGs. Open a look to compare it with Standard.`,
    },
    groups: {
      negative: 'Color negative film',
      slide: 'Slide film',
      cinema: 'Cinema film',
      instant: 'Instant film',
      mono: 'Black-and-white film',
    },
    look: {
      title: (name) => `${name} look for RICOH GR III, IIIx, and IV`,
      heading: (name) => `${name} look`,
      description: 'Compare it with Standard on a RICOH GR photo.',
      about: 'The film',
      film: 'Film',
      maker: 'Maker',
      type: 'Type',
      speed: 'Speed',
      speedValue: (iso, ei) => (ei ? `ISO ${iso}, pushed to EI ${ei}` : `ISO ${iso}`),
      basis: 'Based on',
      basisSource: (film, source) => `${film}, as rendered in ${source}`,
      followTitle: 'Grain and halation',
      follow: (speed, slide, scarlet) =>
        `Turn on Follow Film, and this look also sets up Grain and Halation. Grain Size becomes Auto and follows ${speed}. Grain Style becomes ${slide ? 'Slide' : 'Print'}, unless you use System. Halation Color becomes ${scarlet ? 'Scarlet' : 'Orange'}. It does not turn either effect on or off.`,
      followNone: 'Follow Film has no data for this film, so your Grain and Halation settings stay as they are.',
      monoTitle: 'Keep one color',
      mono: 'Like every black-and-white look, this one works with Partial Color, which keeps one color in the photo.',
      monoLink: 'About Partial Color',
      recipes: 'Recipes with this look',
      similar: 'Similar looks',
      similarNote: 'The closest matches on the photo above.',
      use: 'Use it on your camera',
      useText: 'Install GRKit on your SD card, then choose the look in ADJ › GRK › Film Look. You can also add looks from the phone app.',
      docs: 'How Film Look works',
      disclaimer: (maker) =>
        `This is a rendering of the film, not a product of its maker. GRKit is not affiliated with or endorsed by ${maker}.`,
    },
    recipes: {
      title: 'Film recipes for RICOH GR III, IIIx, and IV',
      description: 'Film recipes for RICOH GR with sample photos and every setting. Add them to your camera with GRKit.',
      heading: 'Recipes',
      lead: 'A recipe holds a look and its camera settings, so you can switch to all of them in one step. Open one to see the photo and the settings.',
      docs: 'How recipes work',
    },
    recipe: {
      title: (name, cameras) => `${name} recipe for ${cameras}`,
      heading: (name) => `${name} recipe`,
      description: (cameras) => `See the sample photo and every setting for ${cameras}.`,
      settings: (camera) => `Settings for ${camera}`,
      look: 'The look in this recipe',
      use: 'Use it on your camera',
      useText: 'Turn on the recipe when you install GRKit, then choose it in ADJ › GRK › Recipes. You can also set the values by hand.',
      credit: (author) => `${author} made this recipe. GRKit entered its settings for the camera.`,
    },
    allCameras: 'RICOH GR III, IIIx, and IV',
    gr3Cameras: 'RICOH GR III and IIIx',
  },
  'zh-Hans': {
    looks: {
      title: (count) => `理光 GR 胶片风格一览：${count} 款，支持 GR III / IIIx / IV`,
      description: (count) => `用同一张照片对比 ${count} 款理光 GR 胶片风格：Portra、Gold、Velvia、Kodachrome、Vision3、Tri-X 等。`,
      heading: '胶片风格',
      lead: (count) => `GRKit 为理光 GR III、IIIx 和 IV 提供 ${count} 款胶片风格，相机拍 JPEG 时直接套用。点开任意一款，可以和“标准”对比。`,
    },
    groups: { negative: '彩色负片', slide: '反转片', cinema: '电影胶片', instant: '即显胶片', mono: '黑白胶片' },
    look: {
      title: (name) => `${name} 胶片风格 · 理光 GR III / IIIx / IV`,
      heading: (name) => `${name} 胶片风格`,
      description: '附理光 GR 实拍照片，可与“标准”对比。',
      about: '胶片信息',
      film: '胶片',
      maker: '厂商',
      type: '类型',
      speed: '感光度',
      speedValue: (iso, ei) => (ei ? `ISO ${iso}，增感至 EI ${ei}` : `ISO ${iso}`),
      basis: '效果依据',
      basisSource: (film, source) => `${film}，参照 ${source} 中的效果`,
      followTitle: '颗粒与光晕',
      follow: (speed, slide, scarlet) =>
        `打开“跟随胶卷”后，选用这款风格会一并调整颗粒感和胶片光晕：颗粒大小设为自动，按 ${speed} 决定；颗粒风格设为${slide ? '正片' : '相纸'}（原本为“系统”时不变）；光晕颜色设为${scarlet ? '猩红色' : '橙色'}。两种效果的开关不受影响。`,
      followNone: '这款胶片没有“跟随胶卷”的数据，选用后颗粒感和胶片光晕保持你原来的设置。',
      monoTitle: '保留一种颜色',
      mono: '和其他黑白风格一样，它可以搭配“局部色彩”，在黑白画面中保留一种颜色。',
      monoLink: '了解局部色彩',
      recipes: '用到这款风格的配方',
      similar: '相近的风格',
      similarNote: '在上方照片上效果最接近的几款。',
      use: '用到相机上',
      useText: '把 GRKit 安装到 SD 卡，然后在 ADJ › GRK › 胶片风格中选择。也可以用手机 App 添加。',
      docs: '胶片风格使用说明',
      disclaimer: (maker) => `这是对胶片效果的模拟，并非胶片厂商的产品。GRKit 与 ${maker} 无隶属关系，也未获其认可。`,
    },
    recipes: {
      title: '理光 GR 胶片配方 · GR III / IIIx / IV',
      description: '理光 GR 胶片配方，附样片和全部参数，可用 GRKit 直接加到相机里。',
      heading: '配方',
      lead: '配方把风格和相机设定存在一起，一步就能切换。点开可以看样片和全部参数。',
      docs: '配方使用说明',
    },
    recipe: {
      title: (name, cameras) => `${name} 配方 · ${cameras}`,
      heading: (name) => `${name} 配方`,
      description: (cameras) => `附样片和 ${cameras} 的全部参数。`,
      settings: (camera) => `${camera} 参数`,
      look: '配方使用的风格',
      use: '用到相机上',
      useText: '安装 GRKit 时勾选这个配方，然后在 ADJ › GRK › 配方中选择。也可以照着参数手动设置。',
      credit: (author) => `配方由 ${author} 创作，GRKit 按相机的设定项录入。`,
    },
    allCameras: '理光 GR III / IIIx / IV',
    gr3Cameras: '理光 GR III / IIIx',
  },
  'zh-Hant': {
    looks: {
      title: (count) => `理光 GR 底片風格總覽：${count} 款，支援 GR III / IIIx / IV`,
      description: (count) => `用同一張照片比較 ${count} 款理光 GR 底片風格：Portra、Gold、Velvia、Kodachrome、Vision3、Tri-X 等。`,
      heading: '底片風格',
      lead: (count) => `GRKit 為理光 GR III、IIIx 和 IV 提供 ${count} 款底片風格，相機拍攝 JPEG 時直接套用。點開任何一款，就能和「標準」比較。`,
    },
    groups: { negative: '彩色負片', slide: '正片', cinema: '電影底片', instant: '拍立得底片', mono: '黑白底片' },
    look: {
      title: (name) => `${name} 底片風格 · 理光 GR III / IIIx / IV`,
      heading: (name) => `${name} 底片風格`,
      description: '附理光 GR 實拍照片，可與「標準」比較。',
      about: '底片資訊',
      film: '底片',
      maker: '廠商',
      type: '類型',
      speed: '感光度',
      speedValue: (iso, ei) => (ei ? `ISO ${iso}，增感至 EI ${ei}` : `ISO ${iso}`),
      basis: '效果依據',
      basisSource: (film, source) => `${film}，參考 ${source} 中的效果`,
      followTitle: '顆粒與光暈',
      follow: (speed, slide, scarlet) =>
        `開啟「跟隨膠卷」後，選用這款風格會一併調整粒紋感和底片光暈：粒紋感大小設為自動，依 ${speed} 決定；粒紋感風格設為${slide ? '正片' : '相紙'}（原本是「系統」時不變）；光暈顏色設為${scarlet ? '猩紅色' : '橙色'}。兩種效果的開關不受影響。`,
      followNone: '這款底片沒有「跟隨膠卷」的資料，選用後粒紋感和底片光暈會維持你原本的設定。',
      monoTitle: '保留一種顏色',
      mono: '和其他黑白風格一樣，它可以搭配「局部色彩」，在黑白畫面中保留一種顏色。',
      monoLink: '認識局部色彩',
      recipes: '使用這款風格的配方',
      similar: '相近的風格',
      similarNote: '在上方照片上效果最接近的幾款。',
      use: '用在相機上',
      useText: '把 GRKit 安裝到 SD 卡，再到 ADJ › GRK › 底片風格中選擇。也可以用手機 App 加入。',
      docs: '底片風格使用說明',
      disclaimer: (maker) => `這是對底片效果的模擬，並非底片廠商的產品。GRKit 與 ${maker} 無關，也未獲得其認可。`,
    },
    recipes: {
      title: '理光 GR 底片配方 · GR III / IIIx / IV',
      description: '理光 GR 底片配方，附範例照片和完整參數，可用 GRKit 直接加到相機裡。',
      heading: '配方',
      lead: '配方把風格和相機設定存在一起，一步就能切換。點開可以看範例照片和完整參數。',
      docs: '配方使用說明',
    },
    recipe: {
      title: (name, cameras) => `${name} 配方 · ${cameras}`,
      heading: (name) => `${name} 配方`,
      description: (cameras) => `附範例照片和 ${cameras} 的完整參數。`,
      settings: (camera) => `${camera} 參數`,
      look: '配方使用的風格',
      use: '用在相機上',
      useText: '安裝 GRKit 時勾選這個配方，再到 ADJ › GRK › 配方中選擇。也可以照著參數手動設定。',
      credit: (author) => `配方由 ${author} 創作，GRKit 依相機的設定項目輸入。`,
    },
    allCameras: '理光 GR III / IIIx / IV',
    gr3Cameras: '理光 GR III / IIIx',
  },
  ja: {
    looks: {
      title: (count) => `RICOH GR のフィルムルック ${count} 種（GR III / IIIx / IV）`,
      description: (count) =>
        `RICOH GR で使えるフィルムルック ${count} 種を同じ写真で比較できます。Portra、Gold、Velvia、Kodachrome、Vision3、Tri-X など。`,
      heading: 'フィルムルック',
      lead: (count) =>
        `GRKit を入れると、RICOH GR III / IIIx / IV で ${count} 種のフィルムルックが使えます。選んだルックはカメラが JPEG に適用します。各ページでスタンダードと見比べられます。`,
    },
    groups: {
      negative: 'カラーネガフィルム',
      slide: 'リバーサルフィルム',
      cinema: '映画用フィルム',
      instant: 'インスタントフィルム',
      mono: 'モノクロフィルム',
    },
    look: {
      title: (name) => `${name} 風のフィルムルック（RICOH GR III / IIIx / IV）`,
      heading: (name) => `${name} のルック`,
      description: 'RICOH GR の写真でスタンダードと比較できます。',
      about: 'フィルムについて',
      film: 'フィルム',
      maker: 'メーカー',
      type: '種類',
      speed: '感度',
      speedValue: (iso, ei) => (ei ? `ISO ${iso}（EI ${ei} に増感）` : `ISO ${iso}`),
      basis: '再現のもと',
      basisSource: (film, source) => `${source} に収録された ${film} の色調`,
      followTitle: '粒状感とハレーション',
      follow: (speed, slide, scarlet) =>
        `「フィルムに連動」をオンにしてこのルックを選ぶと、粒状感とハレーションの設定も変わります。粒状感のサイズはオートになり、${speed} に合わせた大きさになります。スタイルは${slide ? 'リバーサル' : 'プリント'}（「システム」のときは変わりません）、ハレーションの色は${scarlet ? 'スカーレット' : 'オレンジ'}になります。それぞれのオン・オフは変わりません。`,
      followNone: 'このフィルムには「フィルムに連動」用のデータがないため、粒状感とハレーションは今の設定のままです。',
      monoTitle: '一色だけ残す',
      mono: 'ほかのモノクロのルックと同じように、パートカラーと組み合わせて一色だけを残せます。',
      monoLink: 'パートカラーについて',
      recipes: 'このルックを使うレシピ',
      similar: '似ているルック',
      similarNote: '上の写真で仕上がりが近いものです。',
      use: 'カメラで使う',
      useText: 'SD カードに GRKit を入れて、ADJ › GRK › フィルムルックで選びます。スマートフォンのアプリからも追加できます。',
      docs: 'フィルムルックの使い方',
      disclaimer: (maker) =>
        `フィルムの色調を再現したもので、フィルムメーカーの製品ではありません。GRKit は ${maker} とは関係がなく、承認も受けていません。`,
    },
    recipes: {
      title: 'RICOH GR のフィルムレシピ（GR III / IIIx / IV）',
      description: 'RICOH GR のフィルムレシピを、作例とすべての設定値つきで紹介します。GRKit でカメラに追加できます。',
      heading: 'レシピ',
      lead: 'レシピは、ルックとカメラの設定をまとめて保存したものです。ワンステップで切り替えられます。各ページに作例と設定値があります。',
      docs: 'レシピの使い方',
    },
    recipe: {
      title: (name, cameras) => `${name} のレシピ（${cameras}）`,
      heading: (name) => `${name} のレシピ`,
      description: (cameras) => `作例と ${cameras} の設定値を掲載。`,
      settings: (camera) => `${camera} の設定`,
      look: 'このレシピのルック',
      use: 'カメラで使う',
      useText: 'GRKit をインストールするときにこのレシピをオンにして、ADJ › GRK › レシピで選びます。設定値を見ながら手動で設定することもできます。',
      credit: (author) => `${author} さんが作ったレシピです。設定値は GRKit がカメラの項目に合わせて入力しました。`,
    },
    allCameras: 'RICOH GR III / IIIx / IV',
    gr3Cameras: 'RICOH GR III / IIIx',
  },
  ko: {
    looks: {
      title: (count) => `리코 GR 필름 룩 ${count}종 (GR III, IIIx, IV)`,
      description: (count) =>
        `리코 GR용 필름 룩 ${count}종을 같은 사진으로 비교해 보세요. Portra, Gold, Velvia, Kodachrome, Vision3, Tri-X 등.`,
      heading: '필름 룩',
      lead: (count) =>
        `GRKit을 설치하면 리코 GR III, IIIx, IV에서 필름 룩 ${count}종을 쓸 수 있습니다. 고른 룩은 카메라가 JPEG에 바로 적용합니다. 룩을 열면 스탠다드와 비교할 수 있습니다.`,
    },
    groups: {
      negative: '컬러 네거티브 필름',
      slide: '슬라이드 필름',
      cinema: '영화용 필름',
      instant: '즉석 필름',
      mono: '흑백 필름',
    },
    look: {
      title: (name) => `${name} 필름 룩 - 리코 GR III, IIIx, IV`,
      heading: (name) => `${name} 룩`,
      description: '리코 GR 사진에서 스탠다드와 비교해 보세요.',
      about: '필름 정보',
      film: '필름',
      maker: '제조사',
      type: '종류',
      speed: '감도',
      speedValue: (iso, ei) => (ei ? `ISO ${iso}, EI ${ei}로 증감` : `ISO ${iso}`),
      basis: '재현 기준',
      basisSource: (film, source) => `${source}에 수록된 ${film} 색감`,
      followTitle: '입자감과 헐레이션',
      follow: (speed, slide, scarlet) =>
        `필름 연동을 켜고 이 룩을 고르면 입자감과 헐레이션 설정도 함께 바뀝니다. 입자감 크기는 자동이 되어 ${speed}에 맞춰지고, 스타일은 ${slide ? '슬라이드' : '인화'}로 바뀝니다(시스템이면 그대로). 헐레이션 색상은 ${scarlet ? '주홍' : '주황'}이 됩니다. 두 효과의 켜짐/꺼짐은 바뀌지 않습니다.`,
      followNone: '이 필름은 필름 연동 데이터가 없어서 입자감과 헐레이션 설정이 그대로 유지됩니다.',
      monoTitle: '한 가지 색만 남기기',
      mono: '다른 흑백 룩처럼 파트 컬러와 함께 쓰면 사진에 한 가지 색만 남길 수 있습니다.',
      monoLink: '파트 컬러 알아보기',
      recipes: '이 룩을 쓰는 레시피',
      similar: '비슷한 룩',
      similarNote: '위 사진에서 결과가 가장 가까운 룩입니다.',
      use: '카메라에서 쓰기',
      useText: 'SD 카드에 GRKit을 설치한 뒤 ADJ › GRK › 필름 룩에서 고르세요. 휴대폰 앱에서도 추가할 수 있습니다.',
      docs: '필름 룩 사용법',
      disclaimer: (maker) =>
        `필름의 색감을 재현한 것으로, 필름 제조사의 제품이 아닙니다. GRKit은 ${maker}과(와) 관련이 없으며 승인을 받지 않았습니다.`,
    },
    recipes: {
      title: '리코 GR 필름 레시피 (GR III, IIIx, IV)',
      description: '리코 GR 필름 레시피를 샘플 사진과 전체 설정값으로 소개합니다. GRKit으로 카메라에 추가할 수 있습니다.',
      heading: '레시피',
      lead: '레시피는 룩과 카메라 설정을 함께 저장한 것으로, 한 번에 전환할 수 있습니다. 레시피를 열면 샘플 사진과 설정값이 나옵니다.',
      docs: '레시피 사용법',
    },
    recipe: {
      title: (name, cameras) => `${name} 레시피 - ${cameras}`,
      heading: (name) => `${name} 레시피`,
      description: (cameras) => `샘플 사진과 ${cameras} 설정값을 확인하세요.`,
      settings: (camera) => `${camera} 설정`,
      look: '이 레시피의 룩',
      use: '카메라에서 쓰기',
      useText: 'GRKit을 설치할 때 이 레시피를 켠 뒤 ADJ › GRK › 레시피에서 고르세요. 설정값을 보고 직접 맞춰도 됩니다.',
      credit: (author) => `${author} 님이 만든 레시피입니다. 설정값은 GRKit이 카메라 항목에 맞춰 입력했습니다.`,
    },
    allCameras: '리코 GR III, IIIx, IV',
    gr3Cameras: '리코 GR III, IIIx',
  },
  es: {
    looks: {
      title: (count) => `${count} looks de película para RICOH GR III, IIIx y IV`,
      description: (count) =>
        `Compara ${count} looks de película para RICOH GR en la misma foto: Portra, Gold, Velvia, Kodachrome, Vision3, Tri-X y más.`,
      heading: 'Looks de película',
      lead: (count) =>
        `GRKit añade ${count} looks de película a la RICOH GR III, IIIx o IV. La cámara aplica el que elijas a sus JPEG. Abre uno para compararlo con Estándar.`,
    },
    groups: {
      negative: 'Película negativa en color',
      slide: 'Película de diapositivas',
      cinema: 'Película de cine',
      instant: 'Película instantánea',
      mono: 'Película en blanco y negro',
    },
    look: {
      title: (name) => `Look ${name} para RICOH GR III, IIIx y IV`,
      heading: (name) => `Look ${name}`,
      description: 'Compáralo con Estándar en una foto de una RICOH GR.',
      about: 'La película',
      film: 'Película',
      maker: 'Fabricante',
      type: 'Tipo',
      speed: 'Sensibilidad',
      speedValue: (iso, ei) => (ei ? `ISO ${iso}, forzada a EI ${ei}` : `ISO ${iso}`),
      basis: 'Basado en',
      basisSource: (film, source) => `${film}, según la versión de ${source}`,
      followTitle: 'Grano y Halation',
      follow: (speed, slide, scarlet) =>
        `Con Seguir película activado, este look también ajusta Grano y Halation. El tamaño del grano pasa a Auto y sigue ${speed}. El estilo pasa a ${slide ? 'Diapositiva' : 'Copia en papel'}, salvo que uses Sistema. El color de Halation pasa a ${scarlet ? 'Escarlata' : 'Naranja'}. Ninguno de los dos efectos se activa ni se desactiva.`,
      followNone: 'Seguir película no tiene datos de esta película, así que Grano y Halation conservan tus ajustes.',
      monoTitle: 'Conserva un color',
      mono: 'Como todos los looks en blanco y negro, funciona con Conservar color, que deja un solo color en la foto.',
      monoLink: 'Más sobre Conservar color',
      recipes: 'Recetas con este look',
      similar: 'Looks parecidos',
      similarNote: 'Los que más se acercan en la foto de arriba.',
      use: 'Úsalo en tu cámara',
      useText: 'Instala GRKit en la tarjeta SD y elige el look en ADJ › GRK › Film Look. También puedes añadir looks desde la app del móvil.',
      docs: 'Cómo funciona Film Look',
      disclaimer: (maker) =>
        `Es una recreación del aspecto de la película, no un producto de su fabricante. GRKit no está afiliado a ${maker} ni cuenta con su aval.`,
    },
    recipes: {
      title: 'Recetas de película para RICOH GR III, IIIx y IV',
      description: 'Recetas de película para RICOH GR con fotos de ejemplo y todos los ajustes. Añádelas a tu cámara con GRKit.',
      heading: 'Recetas',
      lead: 'Una receta guarda un look junto con los ajustes de la cámara para cambiar a todo en un paso. Abre una para ver la foto y los ajustes.',
      docs: 'Cómo funcionan las recetas',
    },
    recipe: {
      title: (name, cameras) => `Receta ${name} para ${cameras}`,
      heading: (name) => `Receta ${name}`,
      description: (cameras) => `Mira la foto de ejemplo y todos los ajustes para ${cameras}.`,
      settings: (camera) => `Ajustes para ${camera}`,
      look: 'El look de esta receta',
      use: 'Úsala en tu cámara',
      useText: 'Activa la receta al instalar GRKit y elígela en ADJ › GRK › Recetas. También puedes copiar los ajustes a mano.',
      credit: (author) => `Receta creada por ${author}. GRKit ha pasado sus ajustes a los de la cámara.`,
    },
    allCameras: 'RICOH GR III, IIIx y IV',
    gr3Cameras: 'RICOH GR III y IIIx',
  },
  th: {
    looks: {
      title: (count) => `ฟิล์มลุค ${count} แบบสำหรับ RICOH GR III, IIIx และ IV`,
      description: (count) =>
        `เทียบฟิล์มลุค ${count} แบบสำหรับ RICOH GR บนภาพเดียวกัน ทั้ง Portra, Gold, Velvia, Kodachrome, Vision3, Tri-X และอื่น ๆ`,
      heading: 'ฟิล์มลุค',
      lead: (count) =>
        `GRKit เพิ่มฟิล์มลุค ${count} แบบให้ RICOH GR III, IIIx และ IV กล้องจะใส่ลุคที่เลือกลงในภาพ JPEG ให้ทันที เปิดดูแต่ละลุคเพื่อเทียบกับ Standard ได้`,
    },
    groups: {
      negative: 'ฟิล์มสีเนกาทีฟ',
      slide: 'ฟิล์มสไลด์',
      cinema: 'ฟิล์มภาพยนตร์',
      instant: 'ฟิล์มอินสแตนต์',
      mono: 'ฟิล์มขาวดำ',
    },
    look: {
      title: (name) => `ฟิล์มลุค ${name} สำหรับ RICOH GR III, IIIx และ IV`,
      heading: (name) => `ฟิล์มลุค ${name}`,
      description: 'เทียบกับ Standard บนภาพจากกล้อง RICOH GR',
      about: 'ข้อมูลฟิล์ม',
      film: 'ฟิล์ม',
      maker: 'ผู้ผลิต',
      type: 'ประเภท',
      speed: 'ความไวแสง',
      speedValue: (iso, ei) => (ei ? `ISO ${iso} พุชเป็น EI ${ei}` : `ISO ${iso}`),
      basis: 'อ้างอิงจาก',
      basisSource: (film, source) => `${film} ตามโทนสีใน ${source}`,
      followTitle: 'เกรนและ Halation',
      follow: (speed, slide, scarlet) =>
        `ถ้าเปิด Follow Film ไว้ การเลือกลุคนี้จะปรับ Grain และ Halation ให้ด้วย Grain Size จะเป็น Auto โดยอิง ${speed} ส่วน Grain Style จะเป็น ${slide ? 'Slide' : 'Print'} (ถ้าใช้ System อยู่จะไม่เปลี่ยน) และ Halation Color จะเป็น ${scarlet ? 'Scarlet' : 'Orange'} โดยไม่เปิดหรือปิดเอฟเฟกต์ให้`,
      followNone: 'ฟิล์มนี้ไม่มีข้อมูลสำหรับ Follow Film ค่า Grain และ Halation จึงคงเดิม',
      monoTitle: 'เก็บไว้สีเดียว',
      mono: 'ใช้คู่กับ Partial Color ได้เหมือนลุคขาวดำอื่น ๆ เพื่อเก็บสีไว้ในภาพหนึ่งสี',
      monoLink: 'ดูเรื่อง Partial Color',
      recipes: 'สูตรสีที่ใช้ลุคนี้',
      similar: 'ลุคที่คล้ายกัน',
      similarNote: 'ลุคที่ให้ผลใกล้เคียงที่สุดบนภาพด้านบน',
      use: 'ใช้บนกล้อง',
      useText: 'ติดตั้ง GRKit ลงใน SD card แล้วเลือกลุคที่ ADJ › GRK › Film Look หรือจะเพิ่มลุคจากแอปบนมือถือก็ได้',
      docs: 'วิธีใช้ Film Look',
      disclaimer: (maker) =>
        `ลุคนี้จำลองโทนสีของฟิล์ม ไม่ใช่ผลิตภัณฑ์ของผู้ผลิตฟิล์ม GRKit ไม่มีส่วนเกี่ยวข้องกับ ${maker} และไม่ได้รับการรับรองจากบริษัทนี้`,
    },
    recipes: {
      title: 'สูตรสีฟิล์มสำหรับ RICOH GR III, IIIx และ IV',
      description: 'รวมสูตรสีฟิล์มสำหรับ RICOH GR พร้อมภาพตัวอย่างและค่าที่ตั้งทั้งหมด เพิ่มลงกล้องได้ด้วย GRKit',
      heading: 'สูตรสี',
      lead: 'สูตรสีเก็บลุคและการตั้งค่ากล้องไว้ด้วยกัน สลับใช้ได้ในขั้นตอนเดียว เปิดดูแต่ละสูตรเพื่อดูภาพตัวอย่างและค่าที่ตั้ง',
      docs: 'วิธีใช้สูตรสี',
    },
    recipe: {
      title: (name, cameras) => `สูตรสี ${name} สำหรับ ${cameras}`,
      heading: (name) => `สูตรสี ${name}`,
      description: (cameras) => `ดูภาพตัวอย่างและค่าที่ตั้งทั้งหมดสำหรับ ${cameras}`,
      settings: (camera) => `การตั้งค่าสำหรับ ${camera}`,
      look: 'ลุคที่ใช้ในสูตรนี้',
      use: 'ใช้บนกล้อง',
      useText: 'เปิดสูตรสีนี้ตอนติดตั้ง GRKit แล้วเลือกที่ ADJ › GRK › Recipes หรือจะตั้งค่าตามนี้เองก็ได้',
      credit: (author) => `สูตรสีนี้เป็นผลงานของ ${author} ส่วน GRKit นำค่ามาใส่ให้ตรงกับเมนูของกล้อง`,
    },
    allCameras: 'RICOH GR III, IIIx และ IV',
    gr3Cameras: 'RICOH GR III และ IIIx',
  },
};

/** What the rendering of `look` is based on, in words. */
export function lookBasis(language: Language, look: Look): string {
  if (look.source) return LOOK_STRINGS[language].look.basisSource(look.film, LOOK_SOURCES[look.source]);
  return STRINGS[language].looks[look.id] ?? look.film;
}

/** The name of a preset, which its recipes share. */
export const presetName = (preset: Preset): string => preset.recipes[0]!.name;

/** The cameras that a preset has settings for. */
export function presetCameras(language: Language, preset: Preset): string {
  const families = new Set(preset.recipes.map((recipe) => recipe.family));
  const l = LOOK_STRINGS[language];
  return families.size > 1 ? l.allCameras : families.has('gr3') ? l.gr3Cameras : 'RICOH GR IV';
}

/** Two sentences in a row. Chinese and Japanese put no space between them. */
function joined(language: Language, first: string, second: string): string {
  return `${first}${language === 'ja' || language.startsWith('zh') ? '' : ' '}${second}`;
}

/** The title, the description, and the address of a film look or recipe page. */
export function lookPageText(language: Language, page: LookSitePage) {
  const l = LOOK_STRINGS[language];
  const path = pagePath(language, page);
  const content = lookPageContent(page);
  switch (content.kind) {
    case 'looks':
      return { title: `${l.looks.title(LOOKS.length)} · GRKit`, description: l.looks.description(LOOKS.length), path };
    case 'look': {
      const { look } = content;
      const hint = STRINGS[language].lookHints[look.id] ?? '';
      return { title: `${l.look.title(look.name)} · GRKit`, description: joined(language, hint, l.look.description), path };
    }
    case 'recipes':
      return { title: `${l.recipes.title} · GRKit`, description: l.recipes.description, path };
    case 'recipe': {
      const { preset } = content;
      const cameras = presetCameras(language, preset);
      const text = RECIPE_STRINGS[language].presetText[preset.id] ?? '';
      return {
        title: `${l.recipe.title(presetName(preset), cameras)} · GRKit`,
        description: joined(language, text, l.recipe.description(cameras)),
        path,
      };
    }
  }
}

/** The name of a page in the trail that search results show. */
export function lookPageName(language: Language, page: LookSitePage): string {
  const content = lookPageContent(page);
  switch (content.kind) {
    case 'looks':
      return LOOK_STRINGS[language].looks.heading;
    case 'look':
      return content.look.name;
    case 'recipes':
      return LOOK_STRINGS[language].recipes.heading;
    case 'recipe':
      return presetName(content.preset);
  }
}
