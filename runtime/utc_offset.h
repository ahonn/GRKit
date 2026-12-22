#ifndef GRKIT_UTC_OFFSET_H
#define GRKIT_UTC_OFFSET_H
/* The offsets from UTC of UTC Offset (runtime/manage.h), in minutes, west
   to east: each offset that a time zone has, in standard time or in
   daylight saving time. The picture code writes the offset of the setting
   into the Exif tags OffsetTime, OffsetTimeOriginal, and OffsetTimeDigitized
   (runtime/picture.c: picture_exif_offset), as "+05:30". */
#define UTC_OFFSETS 40U
/* "+05:30" and its NUL, the count of each of the three Exif tags. */
#define UTC_OFFSET_CHARS 7U
static const short utc_offsets[UTC_OFFSETS] = {
    -720, -660, -600, -570, -540, -480, -420, -360, -300, -240, -210, -180, -150, -120,
    -60,  0,    60,   120,  180,  210,  240,  270,  300,  330,  345,  360,  390,  420,
    480,  525,  540,  570,  600,  630,  660,  720,  765,  780,  825,  840};
/* The offset of `minutes` in `to`: its sign, two digits of hours, ':', and
   two digits of minutes, then a NUL. The code has no division routine of
   the compiler (__aeabi_uidiv), so a multiply and a shift divide: exact for
   each offset up to 14 hours, and for each remainder below 60. */
static void utc_offset_format(int minutes, char *to)
{
    unsigned m = (unsigned)(minutes < 0 ? -minutes : minutes), hours = m * 1093U >> 16, tens;
    m -= 60U * hours;
    tens = m * 205U >> 11;
    m -= 10U * tens;
    to[0] = minutes < 0 ? '-' : '+';
    to[1] = (char)('0' + (hours >= 10U));
    to[2] = (char)('0' + hours - 10U * (hours >= 10U));
    to[3] = ':';
    to[4] = (char)('0' + tens);
    to[5] = (char)('0' + m);
    to[6] = 0;
}
#endif
