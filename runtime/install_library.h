#ifndef GRKIT_INSTALL_LIBRARY_H
#define GRKIT_INSTALL_LIBRARY_H
/* A part of the installer: the package list and the effects library.
   installer.c includes it once, in its order, after the helpers and the state
   that this part uses.

   PACKAGE.TXT names the files of the package, separated by ASCII whitespace:
   its effects in the inbox and its modules. The effects of the package
   install before the other effects of the library. A package module loads
   only if the list names it, so a merge copy of a new package that leaves
   an old module behind does not load it. Without the list, each package
   module loads.

   A name after '-' is an effect that the site offered and the person did
   not choose: the library does not list it (discover), so an effect that an
   earlier package copied there goes away with the new package. The
   installer deletes no file (copy_effects), so the file stays. Any other
   effect file of the library still loads without a list. An earlier
   runtime skips these names. */
#define NAMES_MAX 64U
#define PACKAGE_FILE_MAX 1024U
/* ASCII whitespace, which separates the names of the list. */
static int text_space(u8 c) { return c==' ' || c=='\t' || c=='\r' || c=='\n'; }
static char package_effects[NAMES_MAX][CATALOG_NAME_SIZE], package_modules[NAMES_MAX][CATALOG_NAME_SIZE];
static char package_left_out[NAMES_MAX][CATALOG_NAME_SIZE];
static u32 package_effect_count, package_module_count, package_left_out_count;
static int package_listed;
/* The list that names the modules (use_package_of). */
static char module_list_path[sizeof(PACKAGE_PATH) + 1] = PACKAGE_PATH;
static int same_name(const char *a, const char *b)
{
    for(;;) {
        char x=*a++, y=*b++;
        if(x>='a' && x<='z') x-=32;
        if(y>='a' && y<='z') y-=32;
        if(x!=y) return 0;
        if(!x) return 1;
    }
}
/* A module file name: <ID>.GRM, 5 to 12 characters. */
static int module_file_name(const char *name, u32 n)
{
    if (n < 5 || n > 12 || name[n - 4] != '.') return 0;
    for (u32 i = 0; i < 3; ++i) if ((name[n - 3 + i] & ~0x20) != "GRM"[i]) return 0;
    return 1;
}
/* The effects (`effects`) and the modules (`modules`) of the list `path`.
   Returns whether the list is there. */
static int read_list(const char *path, int effects, int modules)
{
    static u8 text[PACKAGE_FILE_MAX];
    long have = read_text(path, text, sizeof(text));
    for (long i = 0; i < have;) {
        while (i < have && text_space(text[i])) ++i;
        long start = i;
        while (i < have && !text_space(text[i])) ++i;
        u32 n = (u32)(i - start);
        const char *name = (const char *)text + start;
        if (n && name[0] == '-') {
            if (effects && catalog_name(name + 1, n - 1) && package_left_out_count < NAMES_MAX) {
                copy((u8 *)package_left_out[package_left_out_count], text + start + 1, n - 1);
                package_left_out[package_left_out_count++][n - 1] = 0;
            }
            continue;
        }
        if (!n || n >= CATALOG_NAME_SIZE) continue;
        if (effects && catalog_name(name, n) && package_effect_count < NAMES_MAX) {
            copy((u8 *)package_effects[package_effect_count], text + start, n);
            package_effects[package_effect_count++][n] = 0;
        } else if (modules && module_file_name(name, n) && package_module_count < NAMES_MAX) {
            copy((u8 *)package_modules[package_module_count], text + start, n);
            package_modules[package_module_count++][n] = 0;
        }
    }
    return have >= 0;
}
/* The effects of the package folder, and the modules of the folder of this
   core file (use_package_of). */
static void read_package_list(void)
{
    int one = text_equal(module_list_path, package_path);
    package_effect_count = package_module_count = package_left_out_count = 0;
    package_listed = read_list(package_path, 1, one);
    if (!one) package_listed = read_list(module_list_path, 0, 1);
}
static int package_effect(const char *name)
{
    for (u32 i = 0; i < package_effect_count; ++i) if (same_name(package_effects[i], name)) return 1;
    return 0;
}
/* Whether the package leaves out the effect `name`. */
static int package_leaves_out(const char *name)
{
    for (u32 i = 0; i < package_left_out_count; ++i) if (same_name(package_left_out[i], name)) return 1;
    return 0;
}
static int package_module(const char *name)
{
    if (!package_listed) return 1;
    for (u32 i = 0; i < package_module_count; ++i) if (same_name(package_modules[i], name)) return 1;
    return 0;
}
/* The package effects that `collect` could not copy into the library at
   this power-on. They install from the inbox. */
static char pending[NAMES_MAX][CATALOG_NAME_SIZE];
static u32 pending_count;
static u8 existing[GRKIT_GRF_MAX_SIZE];
/* The names of the effect files to copy from one folder. */
struct effect_names {
    char name[NAMES_MAX][CATALOG_NAME_SIZE];
    u32 count;
};
static struct effect_names copies;
static void effect_name(const char *name, u32 n, void *context)
{
    struct effect_names *list = context;
    if (catalog_name(name, n) && list->count < NAMES_MAX) catalog_copy_name(list->name[list->count++], name);
}
/* List the effect files of `folder` in `copies`: 0, or nonzero when the
   folder does not open or does not list. */
static int list_effects(const char *folder)
{
    copies.count = 0;
    long fd = syscall6(5, (u32)folder, 0xc000, 0, 0, 0, 0);
    if (fd < 0) return 1;
    static const struct directory_calls calls = {directory_read, directory_seek};
    int status = directory_list(fd, directory_entries, sizeof(directory_entries), &calls, effect_name, &copies);
    syscall6(6, fd, 0, 0, 0, 0, 0);
    return status;
}
/* IMPORTED.TXT records the package that the library has: for each listed
   inbox file, its name and the FNV-1a hash of its bytes. A line also has the
   size of the file and the stamp of its times (file_stamp) when the card
   gives them: while both stay the same, a start takes the hash from the line
   and does not read the file. STAMPS.TXT has the same lines with the stamps
   of the last start: the RTOS side and Linux give other stamps, and other
   stamps alone write only STAMPS.TXT. A power loss that cuts that file
   costs a read of the files; one that cut IMPORTED.TXT would make the next
   start copy the package again. */
#define IMPORTED_MAX (NAMES_MAX * 44U)
static u8 record[IMPORTED_MAX], recorded[IMPORTED_MAX], stamps[IMPORTED_MAX];
static u32 record_hex(u32 n, u32 value)
{
    record[n++] = ' ';
    for (int shift = 28; shift >= 0; shift -= 4) record[n++] = (u8)"0123456789ABCDEF"[(value >> shift) & 15];
    return n;
}
static u32 record_line(u32 n, const char *name, u32 hash, int stamped, u32 size, u32 stamp)
{
    u32 k = length(name);
    if (n + k + 29 > IMPORTED_MAX) return n;
    copy(record + n, (const u8 *)name, k); n += k;
    n = record_hex(n, hash);
    if (stamped) { n = record_hex(n, size); n = record_hex(n, stamp); }
    record[n++] = '\r'; record[n++] = '\n';
    return n;
}
/* The words of a line of IMPORTED.TXT after the name: the hash, then the
   size and the stamp. Returns the number of words. */
static u32 recorded_words(const u8 *line, u32 n, u32 *words)
{
    u32 count = 0, i = 0;
    while (i < n && !text_space(line[i])) ++i;
    while (count < 3) {
        while (i < n && (line[i] == ' ' || line[i] == '\t')) ++i;
        u32 value = 0, digits = 0;
        for (; i < n && digits < 8; ++i, ++digits) {
            u8 c = line[i];
            u32 d = c >= '0' && c <= '9' ? (u32)(c - '0') : c >= 'A' && c <= 'F' ? (u32)(c - 'A' + 10) : 16U;
            if (d > 15) break;
            value = value << 4 | d;
        }
        if (digits != 8) break;
        words[count++] = value;
    }
    return count;
}
/* The line of `name` in the `had` bytes of `text`: its start, or -1. `n`
   gets its length. */
static long recorded_line(const u8 *text, long had, const char *name, u32 *n)
{
    u32 k = length(name);
    for (long i = 0; i < had;) {
        long start = i;
        while (i < had && text[i] != '\n') ++i;
        const u8 *line = text + start;
        *n = (u32)(i - start);
        if (i < had) ++i;
        if (*n <= k || !text_space(line[k])) continue;
        char head[CATALOG_NAME_SIZE];
        if (k >= sizeof(head)) continue;
        copy((u8 *)head, line, k);
        head[k] = 0;
        if (same_name(head, name)) return start;
    }
    return -1;
}
/* The hash of `name` in the `had` bytes of `text`, if its line has the same
   size and stamp. */
static int recorded_hash(const u8 *text, long had, const char *name, u32 size, u32 stamp, u32 *hash)
{
    u32 n, words[3];
    long at = recorded_line(text, had, name, &n);
    if (at < 0 || recorded_words(text + at, n, words) != 3 || words[1] != size || words[2] != stamp) return 0;
    *hash = words[0];
    return 1;
}
/* The size and the stamp of a card file without reading it. The RTOS side
   and Linux give other stamps for one file. On Linux the stamp is the
   modification time of stat (the ARM struct stat: the size at word 5, the
   time at word 10); a card without times gives no stamp. */
static int file_stamp(const char *path, u32 *size, u32 *stamp)
{
#ifdef RTOS_NATIVE
    u32 out[2];
    if (syscall6(FAST_FILE_STAMP, (u32)path, (u32)out, 0, 0, 0, 0)) return 0;
    *size = out[0];
    *stamp = out[1];
    return 1;
#else
    u32 st[16];
    if (syscall6(106, (u32)path, (u32)st, 0, 0, 0, 0) < 0 || !st[10]) return 0;
    *size = st[5];
    *stamp = st[10];
    return 1;
#endif
}
/* The length of the name and the hash at the start of a line. */
static u32 line_key(const u8 *line, u32 n)
{
    u32 i = 0;
    while (i < n && line[i] != ' ') ++i;
    if (i < n) ++i;
    while (i < n && line[i] != ' ' && line[i] != '\r' && line[i] != '\n') ++i;
    return i;
}
static u32 next_line(const u8 *text, u32 n, u32 i)
{
    while (i < n && text[i] != '\n') ++i;
    return i < n ? i + 1 : n;
}
/* Whether record `a` has each file of record `b` with the same hash. */
static int has_files(const u8 *a, u32 an, const u8 *b, u32 bn)
{
    for (u32 j = 0; j < bn; j = next_line(b, bn, j)) {
        u32 k = line_key(b + j, bn - j), i = 0;
        while (i < an && (line_key(a + i, an - i) != k || !equal(a + i, b + j, k))) i = next_line(a, an, i);
        if (i >= an) return 0;
    }
    return 1;
}
/* Whether two records list the same files with the same hashes, in any
   order: a package can list its effects in another order. Their sizes and
   stamps can differ: after a start on the other side, or when a card gains
   times. A list names each file once. */
static int same_files(const u8 *a, u32 an, const u8 *b, u32 bn)
{
    return has_files(a, an, b, bn) && has_files(b, bn, a, an);
}
static u32 fnv(const u8 *data, u32 size)
{
    u32 hash = 0x811c9dc5;
    for (u32 i = 0; i < size; ++i) { hash ^= data[i]; hash *= 0x01000193; }
    return hash;
}
/* A key of the files and the hashes of a record, in any order and without
   the sizes and the stamps, which differ between the two sides. */
static u32 record_key(const u8 *text, u32 n)
{
    u32 key = 0;
    for (u32 i = 0; i < n; i = next_line(text, n, i)) key += fnv(text + i, line_key(text + i, n - i));
    return key;
}
/* DELETED.TXT names the package effects that a person deleted from the
   library: a new package leaves them out, also a new version of one, and
   also after a package that does not list them. A name leaves the list when
   the library has the file again, which the phone adds. Each line has one
   name, and the last line the record_key of the package that the list is
   for. The installer renames no file, so it writes DELETED.TMP first: when
   a power loss cuts DELETED.TXT, which then does not end with a key, the
   list comes from DELETED.TMP.

   Before the copy of a new package, keep_deleted adds the effects that
   IMPORTED.TXT names and the library does not have: the library had each
   of them when IMPORTED.TXT was written. A power loss during the copy can
   lose a library file that the copy writes, and IMPORTED.TXT stays old. So
   a later power-on with the same package keeps the list as it is and does
   not add names from IMPORTED.TXT. */
static char deleted[NAMES_MAX][CATALOG_NAME_SIZE];
static u32 deleted_count;
#define DELETED_TEXT_MAX (10U + NAMES_MAX * (CATALOG_NAME_SIZE + 1U))
static u8 deleted_text[DELETED_TEXT_MAX], deleted_list[DELETED_TEXT_MAX];
static int deleted_effect(const char *name)
{
    for (u32 i = 0; i < deleted_count; ++i) if (same_name(deleted[i], name)) return 1;
    return 0;
}
/* Add the effect at the start of each line of the `n` bytes of `text` that
   the library does not have. */
static void note_deleted(const u8 *text, long n)
{
    for (u32 i = 0; (long)i < n; i = next_line(text, (u32)n, i)) {
        u32 k = 0;
        while ((long)(i + k) < n && !text_space(text[i + k])) ++k;
        char name[CATALOG_NAME_SIZE], path[EFFECT_PATH_SIZE];
        if (deleted_count == NAMES_MAX || !catalog_name((const char *)text + i, k)) continue;
        copy((u8 *)name, text + i, k);
        name[k] = 0;
        if (!deleted_effect(name) && join(path, sizeof(path), library_path, name) && missing(path))
            catalog_copy_name(deleted[deleted_count++], name);
    }
}
/* Whether the `n` bytes of `text` end with a key line. */
static int keyed(const u8 *text, long n)
{
    if (n < 10 || text[n - 2] != '\r' || text[n - 1] != '\n') return 0;
    for (long i = n - 10; i < n - 2; ++i)
        if (!((text[i] >= '0' && text[i] <= '9') || (text[i] >= 'A' && text[i] <= 'F'))) return 0;
    return 1;
}
/* Find the deleted effects for the new package of the `n` bytes of
   `record`, with the `had` bytes of IMPORTED.TXT in `recorded`, and write
   DELETED.TXT. Returns 0 when the list cannot be written. */
static int keep_deleted(long had, u32 n)
{
    u8 key[10];
    u32 value = record_key(record, n), m = 0;
    for (int shift = 28; shift >= 0; shift -= 4) key[m++] = (u8)"0123456789ABCDEF"[(value >> shift) & 15];
    key[m++] = '\r';
    key[m++] = '\n';
    long old = read_text(deleted_path, deleted_text, sizeof(deleted_text));
    if (!keyed(deleted_text, old)) old = read_text(deleted_tmp_path, deleted_text, sizeof(deleted_text));
    deleted_count = 0;
    note_deleted(deleted_text, old);
    if (!keyed(deleted_text, old) || !equal(deleted_text + old - sizeof(key), key, sizeof(key))) note_deleted(recorded, had);
    m = 0;
    for (u32 i = 0; i < deleted_count; ++i) {
        u32 k = length(deleted[i]);
        copy(deleted_list + m, (const u8 *)deleted[i], k);
        m += k;
        deleted_list[m++] = '\r';
        deleted_list[m++] = '\n';
    }
    copy(deleted_list + m, key, sizeof(key));
    m += sizeof(key);
    if (old == (long)m && equal(deleted_text, deleted_list, m)) return 1;
    return write_file(deleted_tmp_path, deleted_list, m) && write_file(deleted_path, deleted_list, m);
}
/* Copy the effects of a new package into the library, where each replaces
   the file with the same name. The package is new when the record of its
   listed files names other files or hashes than IMPORTED.TXT. The first
   power-on without the library copies every valid inbox file. The installer
   deletes no file and renames none: on the camera's Linux, a rename does not
   replace a file (on GR IV exFAT it fails with an I/O error), and on GR IV
   exFAT a delete made later lookups fail, also the request that runs
   INSTALL. So the inbox keeps its files, and a copy of the same package does
   not bring back an effect that a person deleted from the library. Nor does
   a new package (DELETED.TXT). If the power fails during a copy,
   IMPORTED.TXT stays old, and a later power-on copies again. */
static void copy_effects(const char *folder, int package)
{
    for (u32 i = 0; i < copies.count; ++i) {
        char from[EFFECT_PATH_SIZE], to[EFFECT_PATH_SIZE];
        if (!join(from, sizeof(from), folder, copies.name[i]) || !join(to, sizeof(to), library_path, copies.name[i])) continue;
        u32 size = read_effect(from, temporary);
        if (!size || !valid_profile(temporary, size)) continue;
        if (read_effect(to, existing) == size && equal(existing, temporary, size)) continue;
        if (!write_file(to, temporary, size) && package && package_effect(copies.name[i]) && pending_count < NAMES_MAX)
            catalog_copy_name(pending[pending_count++], copies.name[i]);
    }
}
static void collect(void)
{
    pending_count = 0;
    long dir = syscall6(5, (u32)library_path, 0xc000, 0, 0, 0, 0);
    int first = dir == -2;
    if (dir >= 0) syscall6(6, dir, 0, 0, 0, 0, 0);
    else if (!first) return;
    u32 n = 0;
    long had = read_text(imported_path, recorded, sizeof(recorded));
    long kept = read_text(stamps_path, stamps, sizeof(stamps));
    for (u32 i = 0; i < package_effect_count; ++i) {
        char from[EFFECT_PATH_SIZE];
        if (!join(from, sizeof(from), inbox_path, package_effects[i])) continue;
        u32 listed = 0, stamp = 0, hash = 0;
        int stamped = file_stamp(from, &listed, &stamp);
        if (stamped && (recorded_hash(stamps, kept, package_effects[i], listed, stamp, &hash) ||
                        recorded_hash(recorded, had, package_effects[i], listed, stamp, &hash))) {
            n = record_line(n, package_effects[i], hash, 1, listed, stamp);
            continue;
        }
        u32 size = read_effect(from, temporary);
        if (size && valid_profile(temporary, size))
            n = record_line(n, package_effects[i], fnv(temporary, size), stamped && size == listed, listed, stamp);
    }
    if (!first && had >= 0 && same_files(recorded, (u32)had, record, n)) {
        if ((had != (long)n || !equal(recorded, record, n)) && (kept != (long)n || !equal(stamps, record, n)))
            write_file(stamps_path, record, n);
        return;
    }
    if (first) {
        long fd = syscall6(5, (u32)inbox_path, 0xc000, 0, 0, 0, 0);
        if (fd < 0) return;
        syscall6(6, fd, 0, 0, 0, 0, 0);
    }
    long made = syscall6(39, (u32)data_path, 0755, 0, 0, 0, 0);
    if (made < 0 && made != -17) return;
    made = syscall6(39, (u32)library_path, 0755, 0, 0, 0, 0);
    if (made < 0 && made != -17) return;
    /* Without DELETED.TXT, IMPORTED.TXT stays old, so that the next
       power-on finds the deleted effects again. */
    int noted = 1;
    if (first) {
        /* The effects of GRKit 1.2 come first, so a package effect with the
           same name replaces an old one. */
        if (!list_effects(legacy_effects_path)) copy_effects(legacy_effects_path, 0);
        if (list_effects(inbox_path)) return;
    } else {
        noted = keep_deleted(had, n);
        copies.count = 0;
        for (u32 i = 0; i < package_effect_count; ++i)
            if (!deleted_effect(package_effects[i])) catalog_copy_name(copies.name[copies.count++], package_effects[i]);
    }
    copy_effects(inbox_path, 1);
    if (!pending_count && noted) write_file(imported_path, record, n);
}
#endif
