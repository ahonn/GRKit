/* Generated from the firmware of gr3-2.10 (crates/grkit-build/src/userdata.rs). Do
   not edit: with the firmware files of the ignored firmware tests, run
   GRKIT_UPDATE_GENERATED=1 cargo test -p grkit-build -- --ignored
   native_headers_match_each_firmware.

   The stored values and the field offsets of the native settings of recipes
   (runtime/native.h). FW_SETTINGS gives the settings object. A field is at
   its offset in the settings record, which is the word at NATIVE_RECORD in
   the object, or the object itself without NATIVE_RECORD. The fields are one
   byte, the color temperature two, and the exposure compensation, the
   exposure step, the Auto ISO limits, and the ISO step are four-byte
   floats. The Snap focus distance (NATIVE_SNAP_DISTANCE_FIELD) is a
   four-byte number of centimetres, -1 for Infinity. The focus setting of
   still pictures (NATIVE_FOCUS_FIELD) is NATIVE_FOCUS_SNAP for Snap. Each offset of a parameter that a type
   does not have is 0, and each code of a type or mode that the camera does
   not have is all ones. StillActiveImageControlSet (NATIVE_ACTIVE_SET_FIELD)
   selects one of NATIVE_SETS sets: 0 is the main set, and the others are the
   Custom sets. Set k keeps its type at NATIVE_TYPE_FIELD + k *
   NATIVE_TYPE_SET_STRIDE, and each parameter at its offset + k * its stride
   of NATIVE_PARAMETER_SET_STRIDES. NATIVE_TYPE_ICONS gives the native icon
   ID of each type, as the native Image Control list shows it, or 0. On GR
   IV, the byte at NATIVE_SENSOR_COLOR_FIELD of the model record
   (FW_MODEL_RECORD) is 1 on GR IV Monochrome. The Image Control of
   movies has its active set, its type, and the parameters of each type
   in the main set in the NATIVE_MOVIE_ fields, with the stored values of
   still pictures. Bit t of NATIVE_MOVIE_TYPES is set for each type t
   that movies have, and each offset of a parameter that movies do not
   have is 0. The white balance of movies has its mode, the shifts of
   each mode, and its color temperature in the NATIVE_MOVIE_ fields too. Bit
   m of NATIVE_MOVIE_MODES is set for each mode m that movies have. */
#ifndef GRKIT_TARGET_NATIVE_H
#define GRKIT_TARGET_NATIVE_H
#define NATIVE_FAMILY_GR3 1
#define NATIVE_RECORD 4U
#define NATIVE_ACTIVE_SET_FIELD 448U
#define NATIVE_TYPE_FIELD 450U
#define NATIVE_TYPE_CODES 11,12,13,14,15,16,22,17,18,19,20,21,255,255,255,255,255,255,255,255,255
#define NATIVE_TYPE_ICONS 358,548,354,357,350,352,23,232,346,356,351,50,0,0,0,0,0,0,0,0,0
#define NATIVE_PARAMETER_FIELDS 456,468,480,498,516,534,552,632,650,0,0,0,0,0,0,0,0,0,0,0,0,458,470,482,500,518,536,554,634,652,0,0,0,0,0,0,0,0,0,0,0,0,0,0,484,502,520,538,556,636,654,570,0,0,0,0,0,0,676,666,0,0,0,0,0,486,504,522,540,558,638,0,572,0,0,0,0,0,0,678,668,0,0,0,0,0,488,506,524,542,560,640,656,574,0,0,0,0,0,0,0,670,0,0,0,0,0,490,508,526,544,562,642,658,576,0,0,0,0,0,0,680,672,0,0,0,2626,2628,2630,2632,2634,2636,2638,2640,2642,0,0,0,0,0,0,0,0,2644,0,0,0,460,472,492,510,528,546,564,644,660,0,0,0,0,0,0,0,0,0,0,0,0,462,474,494,512,530,548,566,646,662,0,578,0,0,0,0,0,0,0,0,0,0,464,476,496,514,532,550,568,648,664,0,0,580,0,0,0,0,0,0,0,0,0,466,478,0,0,0,0,0,0,0,0,0,0,582,674,0,0,0,0,0,0,0,2500,2502,2504,2506,2508,2510,2512,2514,2516,0,0,0,0,0,2518,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0
#define NATIVE_MOVIE_ACTIVE_SET_FIELD 1404U
#define NATIVE_MOVIE_TYPE_FIELD 1406U
#define NATIVE_MOVIE_TYPES 0xbf7U
#define NATIVE_MOVIE_PARAMETER_FIELDS 1412,1422,1432,1448,1464,1480,1496,1570,0,0,0,0,0,0,0,0,0,0,0,0,0,1414,1424,1434,1450,1466,1482,1498,1572,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1436,1452,1468,1484,1500,1574,0,1512,0,0,0,0,0,0,1586,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1438,1454,1470,1486,1502,1576,0,1514,0,0,0,0,0,0,0,0,0,0,0,0,0,1440,1456,1472,1488,1504,1578,0,1516,0,0,0,0,0,0,1588,0,0,0,0,2686,2688,2690,2692,2694,2696,2698,2700,0,0,0,0,0,0,0,0,0,0,0,0,0,1416,1426,1442,1458,1474,1490,1506,1580,0,0,0,0,0,0,0,0,0,0,0,0,0,1418,1428,1444,1460,1476,1492,1508,1582,0,0,1518,0,0,0,0,0,0,0,0,0,0,1420,1430,1446,1462,1478,1494,1510,1584,0,0,0,1520,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,2560,2562,2564,2566,2568,2570,2572,2574,2576,0,0,0,0,0,2578,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0
#define NATIVE_SETS 3U
#define NATIVE_TYPE_SET_STRIDE 2U
#define NATIVE_PARAMETER_SET_STRIDES 226,226,226,226,226,226,226,226,226,0,0,0,0,0,0,0,0,0,0,0,0,226,226,226,226,226,226,226,226,226,0,0,0,0,0,0,0,0,0,0,0,0,0,0,226,226,226,226,226,226,226,226,0,0,0,0,0,0,226,226,0,0,0,0,0,226,226,226,226,226,226,0,226,0,0,0,0,0,0,226,226,0,0,0,0,0,226,226,226,226,226,226,226,226,0,0,0,0,0,0,0,226,0,0,0,0,0,226,226,226,226,226,226,226,226,0,0,0,0,0,0,226,226,0,0,0,20,20,20,20,20,20,20,20,20,0,0,0,0,0,0,0,0,20,0,0,0,226,226,226,226,226,226,226,226,226,0,0,0,0,0,0,0,0,0,0,0,0,226,226,226,226,226,226,226,226,226,0,226,0,0,0,0,0,0,0,0,0,0,226,226,226,226,226,226,226,226,226,0,0,226,0,0,0,0,0,0,0,0,0,226,226,0,0,0,0,0,0,0,0,0,0,226,226,0,0,0,0,0,0,0,20,20,20,20,20,20,20,20,20,0,0,0,0,0,20,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0
#define NATIVE_MODE_FIELD 376U
#define NATIVE_MODE_CODES 0,1,65535,65535,2,3,4,5,6,7,8,9,17,11,14,255,254,253
#define NATIVE_SHIFT_FIELDS 404,378,406,380,0,0,0,0,408,382,410,384,412,386,414,388,416,390,418,392,420,394,422,396,424,398,426,400,428,402,0,0,0,0,0,0
#define NATIVE_TEMPERATURE_FIELD 430U
#define NATIVE_MOVIE_MODE_FIELD 1332U
#define NATIVE_MOVIE_MODES 0x3fff1U
#define NATIVE_MOVIE_SHIFT_FIELDS 1360,1334,0,0,0,0,0,0,1364,1338,1366,1340,1368,1342,1370,1344,1372,1346,1374,1348,1376,1350,1378,1352,1380,1354,1382,1356,1384,1358,0,0,0,0,0,0
#define NATIVE_MOVIE_TEMPERATURE_FIELD 1386U
#define NATIVE_CORRECTION_FIELDS 1232,1234,1134,1238
#define NATIVE_EXPOSURE_FIELD 32U
#define NATIVE_EXPOSURE_STEP_FIELD 48U
#define NATIVE_ISO_UPPER_FIELD 332U
#define NATIVE_ISO_LOWER_FIELD 340U
#define NATIVE_ISO_STEP_FIELD 56U
#define NATIVE_METERING_FIELD 326U
#define NATIVE_ND_FIELD 370U
#define NATIVE_SNAP_DISTANCE_FIELD 304U
#define NATIVE_FOCUS_FIELD 284U
#define NATIVE_FOCUS_SNAP 10U
#endif
