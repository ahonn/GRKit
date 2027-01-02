static const char target_marker[] __attribute__((used)) = "GRKIT_TARGET=gr3-2.10";
static const char version_marker[] __attribute__((used)) = "GRKIT_VERSION=0.0.0";
#define NATIVE_HEADER "targets/gr3-2.10-native.h"
#define MAX_COUNT 0x32U
#define MAX_CHUNKS 0x6U
#define ICONS_PER_CHUNK 0x28U
#define ICON_STRIDE 0x1908U
#define HOST_ICON_COUNT 0x1eU
#define MAP_BASE 0x51000000U
#define MAP_SIZE 0xf000000U
#define HEAP_END 0x60000000U
#define TABLE_BYTES 0x68U
#define SETTINGS_IC_TYPE 0x77cU
#define IC_TYPE_COUNT 0x1aU
#define PATCH_COUNT 0x2U
#define CODE_RELOCATION_COUNT 0x1U
#define TAIL_SYMBOL 0U
#define TAIL_BYTES 0x0U
static const u32 relocation_words[] = { /* 2584 values, SHA-256 27aa2d514b953af8805fffd9083f9526939dae7bb25acc0ab5ce379f0c926c32 */ };
static const struct relocation_window relocation_windows[] = {
{0x53010600,0,512,1,0,1},
{0x53010700,512,448,1,0,1},
{0x530003f0,960,24,0,0,0},
{0x55002b6c,984,64,0,1,1},
{0x55018fcc,1048,64,0,1,1},
{0x53010200,1112,768,1,0,1},
{0x53dcf500,1880,192,1,0,1},
{0x550186f4,2072,64,0,1,1},
{0x55018d54,2136,64,1,1,1},
{0x55018cb0,2200,64,0,1,1},
{0x55018e0c,2264,64,0,1,1},
{0x53dc2774,2328,64,0,0,1},
{0x53dc28f8,2392,64,0,0,1},
{0x53dc299c,2456,64,1,0,1},
{0x53dc2404,2520,64,0,0,1},
};
static const u32 relocation_symbols[] = { /* 16 values, SHA-256 b33a69ee2119784114664bdbbc220541d13945193ec966d2c738e1e4a9cc42e1 */ };
static const struct relocation_source relocation_sources[] = {
{0,5,0,0,0xffff,0},
{1,2,0,0,0xffff,256},
{2,2,0,1,0xffff,256},
{3,4,0,0,0xffff,4},
{4,0,0,3,0xffff,64},
{5,0,0,4,0xffff,64},
{6,2,0,5,0xffff,256},
{7,0,0,6,0xffff,752},
{8,0,0,7,0xffff,64},
{9,0,0,8,0xffff,64},
{10,0,0,9,0xffff,64},
{11,0,0,10,0xffff,64},
{12,0,0,11,0xffff,64},
{13,0,0,12,0xffff,64},
{14,0,0,13,0xffff,64},
{15,0,0,14,0xffff,64},
};
#define RELOCATION_SYMBOL_COUNT 16U
#define RELOCATION_WINDOW_COUNT 15U
static const struct relocation_tables relocation_tables = {relocation_windows,15,relocation_words,relocation_symbols,16,relocation_sources,16,2,0x10000,0x0};
static u32 relocated[RELOCATION_SYMBOL_COUNT];
static const u32 symbol_points[] = {0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0};
static const u32 window_optional[] = {0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0,0x0};
static const u32 patch_symbols[] = {0xffff,0xffff};
static const u32 patch_compare[] = {0x0,0x0};
#define RELOCATION_REFERENCE_COUNT 0U
static const u32 relocation_references[] = {};
#define ARRAY_COUNT (relocated[1] + 0x0U)
#define ARRAY_COUNT_SYMBOL 1U
#define ARRAY_TABLE (relocated[2] + 0x0U)
#define ARRAY_TABLE_SYMBOL 2U
#define HEAP_MIN (relocated[3] + 0x0U)
#define HEAP_MIN_SYMBOL 3U
#define ENGLISH_SLOT (relocated[4] + 0x4U)
#define STOCK_RECORD (relocated[5] + 0x0U)
#define SETTINGS_DOMAIN (relocated[6] + 0x0U)
#define BASE_GAMMA (relocated[7] + 0x0U)
#define ICON_PIXEL_BASE_SLOT (relocated[8] + 0x0U)
static const u32 table_symbols[] = {0x9,0xa,0xb};
#define TABLE_ADDRESS(i) relocated[table_symbols[i]]
static const u32 initialized_symbols[] = {0xc,0xd,0xe,0xf};
#define GUARD_PAIR_COUNT 0U
static const u32 guard_symbols[] = {};
#define RTOS_IDENTITY 0x53002038U
#define RTOS_IDENTITY_COUNT 4U
static const u32 rtos_identities[] = {0x1b150a02,0x1c141402,0x110b3c01,0x12144601};
static const char rtos_cameras[] = "GR III\0GR III\0GR IIIx\0GR IIIx";
#define PLAN_PATH "/media/storage1/SCRIPT/GRKIT/PLAN.BIN"
#define RAM_PLAN_PATH "/tmp/grkit-plan.bin"
#define PLAN_TMP_PATH "/media/storage1/SCRIPT/GRKIT/PLAN.TMP"
#define LOCK_PATH "/media/storage1/SCRIPT/GRKIT/INSTALL.LCK"
#define DONE_PATH "/media/storage1/SCRIPT/GRKIT/INSTALL.OK"
#define FAILED_PATH "/media/storage1/SCRIPT/GRKIT/INSTALL.ERR"
#define INBOX_PATH "/media/storage1/SCRIPT/GRKIT/EFFECTS"
#define PACKAGE_DIRECTORY "/media/storage1/SCRIPT/GRKIT"
#define PACKAGE_PATH "/media/storage1/SCRIPT/GRKIT/PACKAGE.TXT"
#define RECIPES_INBOX_PATH "/media/storage1/SCRIPT/GRKIT/RECIPES.BIN"
#define DATA_PATH "/media/storage1/GRKIT"
#define IMPORTED_PATH "/media/storage1/GRKIT/IMPORTED.TXT"
#define STAMPS_PATH "/media/storage1/GRKIT/STAMPS.TXT"
#define DELETED_PATH "/media/storage1/GRKIT/DELETED.TXT"
#define DELETED_TMP_PATH "/media/storage1/GRKIT/DELETED.TMP"
#define LIBRARY_PATH "/media/storage1/GRKIT/EFFECTS"
#define STATE_PATH "/media/storage1/GRKIT/STATE.TXT"
#define RECIPES_STATE_PATH "/media/storage1/GRKIT/RECIPES.TXT"
#define RECIPES_STATE_TMP_PATH "/media/storage1/GRKIT/RECIPES.TMP"
#define STATE_TMP_PATH "/media/storage1/GRKIT/STATE.TMP"
#define DIAL_SETS_PATH "/media/storage1/GRKIT/USERMODE.TXT"
#define DIAL_SETS_TMP_PATH "/media/storage1/GRKIT/USERMODE.TMP"
#define REPORT_PATH "/media/storage1/GRKIT/REPORT.TXT"
#define RELOCATION_PATH "/media/storage1/GRKIT/RELOC.BIN"
#define SAFE_PATH "/media/storage1/GRKIT/SAFE"
#define SAFE_TEXT_PATH "/media/storage1/GRKIT/SAFE.TXT"
#define PROFILE_PATH "/media/storage1/GRKIT/PROFILE"
#define PROFILE_TEXT_PATH "/media/storage1/GRKIT/PROFILE.TXT"
#define LEGACY_STATE_PATH "/media/storage1/SCRIPT/PLUGINS/STATE.TXT"
#define LEGACY_STATE_TMP_PATH "/media/storage1/SCRIPT/PLUGINS/STATE.TMP"
#define LEGACY_EFFECTS_PATH "/media/storage1/SCRIPT/PLUGINS/EFFECTS"
#define CORE_STATE_COUNT 20U
#define CORE_STATE_IDS 861965461,484706023,790270076,977751003,826089556,458876999,697053196,660632122,618415657,862826181,360900158,233827622,609169099,346689626,34171261,112067390,514337793,672064233,809375371,452306399
#define LEGACY_STATE_COUNT 6U
#define LEGACY_STATE_FROM 495043802U,684634731U,161811731U,541741532U,957718554U,733922165U
#define LEGACY_STATE_TO 861965461U,484706023U,604351797U,157666443U,247126882U,790270076U
#define PARAMETER_KEY_BASE 990000000U
#define PARAMETER_VALUE_MAX 387420488U
#define TONING_KEY_BASE 990032768U
#define RECIPE_VALUE_MAX 536870911U
#define STATE_TEXT_MAX 16384U
#define GRKIT_VERSION "0.0.0"
#define MODULES_PATH "/media/storage1/GRKIT/MODULES"
#define PACKAGE_MODULES_PATH "/media/storage1/SCRIPT/GRKIT/MODULES"
#define POINT_VIEWFINDER_OVERLAY 0x4U
#define POINT_MENU_PAGE 0x1U
#define POINT_PICTURE_ENCODE 0x10U
#define POINT_MODE_DIAL 0x100U
#define POINT_PICTURE_XMP 0x400U
#define POINT_FOCUS 0x10000U
#define POINT_SNAP_DIAL 0x20000U
#define POINT_LIVE_EXPOSURE 0x4000U
#define BUILD_POINTS 0x0U
static const char *const core_setting_names[] = { /* 23 values, SHA-256 734c90602e6729f2a3438b385ddb856015711f8303723d8b760bbd685e35bd3f */ };
static const u32 core_setting_points[] = {0x12,0xc,0x20,0x40,0xc,0x0,0x0,0x84,0x84,0x210,0x210,0x210,0x800,0x1000,0x1000,0x1000,0x2000,0x1000,0x8000,0x1000,0x1000,0x0,0x0};
#define RTOS_EXECUTABLE_END 0x55000000U
#define CORE_VIEWFINDER 0x0U
#define CORE_EXPORT_COUNT 0U
static const u32 core_exports[] = {};
static const u8 stock_record[] __attribute__((aligned(4))) = { /* 84 values, SHA-256 d1c1719f675e9a47d0e29a12b89645cbca01118d5b0fd6199887c85748f5e795 */ };
static const u8 off_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 66b76a084babf84ee76db752198797fffeac6a0cfb491d883043499031e02b33 */ };
static const u8 grkit_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 8daa7522039e76004d273927f937c4a419594664c8c32f7b02bd7c515ffe272d */ };
static const u8 version_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 e239340476014064a1d36a3dddfb164bfbe4731b325a6ffb08a64397a39e44a6 */ };
static const u8 modules_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 c63d6fe4548456b6724e152bfa63bdadcf44163e6bb2b9e13a1842e9a9a4acea */ };
static const u8 modules_off_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 b9fbdee6ffee02a4e4663ecd9b3ef74a8216ce39f2bb8495dab46a7fb7e942c2 */ };
static const u8 rotate_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 8a5f3688e3432fc4c20d670e4b092cf937baf93ebd9db2e934d4e3ce63ae2d56 */ };
static const u8 update_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 8ddfd7452751bc907391a6957d788e12c54a5e1dc5c13acf6224c5e102e83f38 */ };
static const u8 modules_update_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 df74e3d471b91ebdf5e322dc862b8a9488e2bd874ca2392b128aebba979a9d2b */ };
static const u8 tab_current_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 b3026d13025cd22bcfae9d02aaa85a985787bfb0c8cb24b6a27d3e47663c165b */ };
static const u8 tab_focused_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 2f7e6c931326222db3c1d81be916a517fcb22e288769480b823ed73b8f043d2b */ };
static const u8 tab_other_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 eb466aa96dfaaf2b5927c1ce12811efc9499f222dc5848ddafd1898186f3d1d2 */ };
#define SCALE_LABEL_WIDTH 30U
#define SCALE_LABEL_HEIGHT 20U
static const u8 scale_feet_pixels[] __attribute__((aligned(4))) = { /* 2400 values, SHA-256 3035b84a34c34a48cf875d679bf732869c4b70c8e01f9a1a6c904e721f5bc1ef */ };
static const u8 scale_sixteen_pixels[] __attribute__((aligned(4))) = { /* 2400 values, SHA-256 39ce4c2f7f5579af5c39910e572b3987d7875b3aa451cf90726fb42d0a56148b */ };
static const u8 recipe_card_pixels[] __attribute__((aligned(4))) = { /* 6400 values, SHA-256 08f40ffcc7f1ac6a7839fba8956becc7493be6a5f2f7cb4a23f4752dda76fff8 */ };
#define MENU_TEXT_BYTES 17302U
static const u8 menu_text[] __attribute__((aligned(4))) = { /* 17302 values, SHA-256 18b1528059854f0e30fffac3426d7e80d5ee3f6bee8a1e350bd95e091d9b0bff */ };
#define LABELS_BYTES 88444U
static const u8 overlay_labels[] __attribute__((aligned(4))) = { /* 88444 values, SHA-256 24c97386b6168f4e6ebdc8616cda7a62a9415b8e8bf32b0355e47a73aec4d2fb */ };
static const u8 stock_tables[] __attribute__((aligned(4))) = { /* 312 values, SHA-256 43c6a333770e97d39d0749933c4cc8fd3d39ab51233e06eaefe7dda15bae5cb6 */ };
static const u32 code_relocations[] = {0x0,0x0};
static const u8 before_0[] __attribute__((aligned(4))) = {0,0,0,0,0,0,0,0};
static u8 after_0[] __attribute__((aligned(4))) = {64,35,1,88,1,2,3,4};
static const u8 before_1[] __attribute__((aligned(4))) = {244,49,208,229};
static u8 after_1[] __attribute__((aligned(4))) = {0,0,0,234};
static struct patch patches[] = {
{0x53002080,8,0,before_0,after_0},
{0x531a48f0,4,0,before_1,after_1},
};
static const u32 patch_points[] = {0x0,0x0};
