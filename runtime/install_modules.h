#ifndef GRKIT_INSTALL_MODULES_H
#define GRKIT_INSTALL_MODULES_H
_Static_assert(MANAGE_COLOR_ONLY == GRM_COLOR_ONLY, "MENU knows the status of a color-only module");
/* A part of the installer: the link of the modules and the module array.
   installer.c includes it once, in its order, after the helpers and the state
   that this part uses. */
/* The header entries of the module pages (runtime/abi.h): GRKIT_MODULE_PAGE_WORDS words each. */
static u32 module_pages[GRKIT_MODULE_PAGES_MAX * GRKIT_MODULE_PAGE_WORDS], module_page_count;
/* The first two words of a filter go to GRKIT_HOST_MODULE_FILTERS.
   The third word sorts the filters by stage before the header is written. */
static u32 module_filters[GRKIT_MODULE_FILTERS_MAX * 3], module_filter_count;
static u32 module_layers[GRKIT_MODULE_LAYERS_MAX * 4], module_layer_count;
/* Descriptor and tile-base pairs, in module and declaration order. */
static u32 module_indicators[GRKIT_INDICATORS_MAX * 2], module_indicator_count;
static u32 module_status_icons, module_native_slots, module_legacy_tone_owner;
static u8 module_code[GRM_MAX_SEGMENT], module_data[GRM_MAX_SEGMENT];
/* Insert the `width`-word `entry` into `table`, which holds `*count` entries
   in the order of the high half of their word `key`: after the entries whose
   high half is the same or lower. */
static void insert_sorted(u32 *table, u32 *count, u32 width, u32 key, const u32 *entry)
{
    u32 at_slot = (*count)++;
    for (; at_slot && table[(at_slot - 1) * width + key] >> 16 > entry[key] >> 16; --at_slot)
        for (u32 w = 0; w < width; ++w) table[at_slot * width + w] = table[(at_slot - 1) * width + w];
    for (u32 w = 0; w < width; ++w) table[at_slot * width + w] = entry[w];
}
/* The handle of a setting that a page or a layer of module i names
   (struct grm_layer): its own setting, or the handle of a used one. */
static u32 module_handle(u32 i, const u32 *use_handles, u32 setting)
{
    if (setting == GRM_NO_SETTING) return GRM_NO_SETTING;
    return setting & GRM_USED ? use_handles[setting & ~GRM_USED] : module_first[i] + setting;
}
/* The number of values of a setting handle. */
static u32 handle_values(u32 handle)
{
    if (IS_CORE_SETTING(handle)) return core_setting_values[CORE_SETTING(handle)];
    return handle < setting_total ? setting_values[handle] : 0;
}
/* The modules whose settings each loaded module uses, a bit each. */
static u32 module_needs[GRKIT_MODULES_MAX];
/* The module that has setting `k` of the table, or GRKIT_MODULES_MAX. */
static u32 setting_module(u32 k)
{
    for (u32 m = 0; m < module_count; ++m)
        if ((module_usable >> m & 1) && k - module_first[m] < module_settings[m]) return m;
    return GRKIT_MODULES_MAX;
}
/* Validate the resolved setting of an icon before copying module code. */
_Static_assert(GRM_LABELS == GRKIT_MODULE_LABEL_COUNT, "Module label icons name the core labels");
static int module_icon_valid(u32 i, const u32 *uses, u32 base, u32 address, u32 tile_count)
{
    const u8 *icon = grm_code_at(&module, module_code, base, address, GRM_ICON);
    u32 kind = grm_word(icon + GRM_ICON_KIND_AT), named = grm_word(icon + GRM_ICON_SETTING_AT);
    u32 handle = module_handle(i, uses, named), first = grm_word(icon + GRM_ICON_FIRST_TILE_AT);
    if (kind == GRM_ICON_TONE) return handle == GRKIT_CORE_TONE;
    if (named == GRM_NO_SETTING || handle == GRM_NO_SETTING) return 1;
    u32 values = handle == GRKIT_CORE_TONE ? count + 1 : handle_values(handle);
    /* A label needs one core label for each value of its setting. The core
       gives the label of each value of CORE.ASPECT from label 0
       (framing_label). */
    if (kind == GRM_ICON_LABEL && handle == GRKIT_CORE_ASPECT && !first) return values != 0;
    if (kind == GRM_ICON_LABEL) return values && first < GRKIT_MODULE_LABEL_COUNT && values <= GRKIT_MODULE_LABEL_COUNT - first;
    return values && first < tile_count && values <= tile_count - first;
}
/* Validate and relocate shared enabled conditions from the unpatched copy. */
static int module_conditions_valid(u32 i, const u32 *uses, u32 base, u32 address, u32 n)
{
    const u8 *conditions = grm_code_at(&module, module_code, base, address, n * GRM_CONDITION);
    for (u32 r = 0; r < n; ++r) {
        const u8 *c = conditions + r * GRM_CONDITION;
        u32 handle = module_handle(i, uses, grm_word(c));
        if (handle == GRM_NO_SETTING) continue;
        u32 values = handle == GRKIT_CORE_TONE ? count + 1 : handle_values(handle);
        if (grm_word(c + GRM_CONDITION_VALUE_AT) >= values) return 0;
    }
    return 1;
}
static void module_conditions_patch(u32 i, const u32 *uses, u32 base, u32 address, u32 n)
{
    const u8 *conditions = grm_code_at(&module, module_code, base, address, n * GRM_CONDITION);
    for (u32 r = 0; r < n; ++r)
        store(address + r * GRM_CONDITION, module_handle(i, uses, grm_word(conditions + r * GRM_CONDITION)));
}
/* Read references from the unpatched copy, so shared icon descriptors and
   shared condition arrays can be patched more than once safely. */
static void module_icon_patch(u32 i, const u32 *uses, u32 base, u32 address)
{
    const u8 *icon = grm_code_at(&module, module_code, base, address, GRM_ICON);
    u32 named = grm_word(icon + GRM_ICON_SETTING_AT), handle = module_handle(i, uses, named);
    store(address + GRM_ICON_SETTING_AT, handle);
    if (named != GRM_NO_SETTING && handle == GRM_NO_SETTING) store(address + GRM_ICON_KIND_AT, 0);
}

/* One pass of install_modules. The modules of `broken` failed in an earlier
   pass: they keep their status and their memory, and their settings are
   missing. */
static int install_pass(u32 code, u32 array, u32 pixels, const u32 *icon_bases, u32 broken)
{
    struct grm_symbol symbols[CORE_EXPORT_COUNT + 1];
    u32 n = 0, code_at = code;
    for (; n < CORE_EXPORT_COUNT; ++n) {
        symbols[n].hash = core_exports[n * 2];
        symbols[n].value = relocated[TAIL_SYMBOL] + core_exports[n * 2 + 1];
    }
    /* grkit_self: the context of the module that links. */
    u32 self = n++;
    symbols[self].hash = fnv((const u8 *)"grkit_self", sizeof("grkit_self") - 1);
    /* The settings table. A saved setting has its state file ID; a second
       setting with the same ID is not saved. The choices of the GRKit
       tab, those of the effects, and the kept values follow the settings
       of the modules. A kept value has no values, so nothing uses it as a
       setting: a recipe tells that the module is missing. */
    u32 choices = CHOICE_ENTRIES(module_count, listed_count), total = setting_total + choices + kept_count;
    u32 table_buf[SETTINGS_WORDS(GRKIT_MODULE_SETTINGS_MAX)];
    table_buf[0] = total;
    table_buf[1] = 0;
    for (u32 k = 0; k < setting_total; ++k) {
        u32 off = SETTINGS_ENTRY(k), id = 0;
        if (setting_flags[k] & GRM_SETTING_SAVED) {
            id = grm_state_id(setting_names[k]);
            for (u32 j = 0; j < k; ++j)
                if (table_buf[SETTINGS_ENTRY(j)] == id) {
                    print("GR_MODULE_SETTING_UNSAVED "); print(setting_names[k]); print("\n");
                    id = 0;
                }
        }
        table_buf[off] = id;
        table_buf[off + 1] = setting_defaults[k];
        table_buf[off + 2] = setting_values[k];
    }
    for (u32 i = 0; i < module_count; ++i) {
        u32 off = SETTINGS_ENTRY(setting_total + MANAGE_PER_MODULE * i);
        table_buf[off] = manage_id(i, "OFF");
        table_buf[off + 1] = module_off[i];
        table_buf[off + 2] = 2;
        table_buf[off + 3] = manage_id(i, "POS");
        table_buf[off + 4] = module_position[i];
        table_buf[off + 5] = MANAGE_POS_VALUES;
        table_buf[off + 6] = manage_id(i, "ROWS");
        table_buf[off + 7] = module_rows[i];
        table_buf[off + 8] = 1U << MANAGE_OPTION_VALUES;
    }
    for (u32 i = 0; i < listed_count; ++i) {
        u32 off = SETTINGS_ENTRY(setting_total + MANAGE_PER_MODULE * module_count + i);
        table_buf[off] = effect_choice_id(i);
        table_buf[off + 1] = listed_choice[i];
        table_buf[off + 2] = EFFECT_CHOICE_VALUES;
    }
    /* The GRKit switch, Enable at Start, Distance Unit, Uncropped RAW,
       Simplified Info. Battery, Custom Picture, Show Text,
       Effect Icons in Playback, Battery Percentage, Partial Color Base,
       Follow Film, Exposure Preview, the focus settings, UTC Offset, and Snap
       Dial follow the choices of the effects. apply_state restores the saved values. The
       order of the values of each module follows them. */
    u32 switch_handle = setting_total + MANAGE_PER_MODULE * module_count + listed_count;
    u32 start_handle = switch_handle + 1, unit_handle = start_handle + 1, raw_handle = unit_handle + 1;
    u32 battery_handle = raw_handle + 1, goodbye_handle = battery_handle + 1;
    u32 goodbye_text_handle = goodbye_handle + 1, playback_info_handle = goodbye_text_handle + 1;
    u32 battery_percent_handle = playback_info_handle + 1, keep_look_handle = battery_percent_handle + 1;
    u32 follow_handle = keep_look_handle + 1, exposure_preview_handle = follow_handle + 1;
    u32 focus_handle = exposure_preview_handle + 1, utc_offset_handle = focus_handle + FOCUS_SETTINGS;
    u32 snap_dial_handle = utc_offset_handle + 1, order_handle = snap_dial_handle + 1;
    {
        u32 off = SETTINGS_ENTRY(switch_handle);
        table_buf[off] = grm_state_id(MANAGE_SWITCH_KEY);
        table_buf[off + 1] = all_off;
        table_buf[off + 2] = 2;
        off = SETTINGS_ENTRY(start_handle);
        table_buf[off] = grm_state_id(MANAGE_START_KEY);
        table_buf[off + 1] = start_choice;
        table_buf[off + 2] = MANAGE_START_VALUES;
        off = SETTINGS_ENTRY(unit_handle);
        table_buf[off] = grm_state_id(MANAGE_UNIT_KEY);
        table_buf[off + 1] = MANAGE_UNIT_METERS;
        table_buf[off + 2] = MANAGE_UNIT_VALUES;
        off = SETTINGS_ENTRY(raw_handle);
        table_buf[off] = grm_state_id(MANAGE_RAW_KEY);
        table_buf[off + 1] = MANAGE_RAW_OFF;
        table_buf[off + 2] = MANAGE_RAW_VALUES;
        off = SETTINGS_ENTRY(battery_handle);
        table_buf[off] = grm_state_id(MANAGE_BATTERY_KEY);
        table_buf[off + 1] = 0;
        table_buf[off + 2] = MANAGE_BATTERY_VALUES;
        off = SETTINGS_ENTRY(goodbye_handle);
        table_buf[off] = grm_state_id(MANAGE_GOODBYE_KEY);
        table_buf[off + 1] = MANAGE_GOODBYE_ON;
        table_buf[off + 2] = MANAGE_GOODBYE_VALUES;
        off = SETTINGS_ENTRY(goodbye_text_handle);
        table_buf[off] = grm_state_id(MANAGE_GOODBYE_TEXT_KEY);
        table_buf[off + 1] = MANAGE_GOODBYE_TEXT_ON;
        table_buf[off + 2] = MANAGE_GOODBYE_TEXT_VALUES;
        off = SETTINGS_ENTRY(playback_info_handle);
        table_buf[off] = grm_state_id(MANAGE_PLAYBACK_INFO_KEY);
        table_buf[off + 1] = MANAGE_PLAYBACK_INFO_ON;
        table_buf[off + 2] = MANAGE_PLAYBACK_INFO_VALUES;
        off = SETTINGS_ENTRY(battery_percent_handle);
        table_buf[off] = grm_state_id(MANAGE_BATTERY_PERCENT_KEY);
        table_buf[off + 1] = 0;
        table_buf[off + 2] = MANAGE_BATTERY_PERCENT_VALUES;
        off = SETTINGS_ENTRY(keep_look_handle);
        table_buf[off] = grm_state_id(MANAGE_KEEP_LOOK_KEY);
        table_buf[off + 1] = 0;
        table_buf[off + 2] = MANAGE_KEEP_LOOK_VALUES;
        off = SETTINGS_ENTRY(follow_handle);
        table_buf[off] = grm_state_id(MANAGE_FOLLOW_KEY);
        table_buf[off + 1] = 0;
        table_buf[off + 2] = MANAGE_FOLLOW_VALUES;
        off = SETTINGS_ENTRY(exposure_preview_handle);
        table_buf[off] = grm_state_id(MANAGE_EXPOSURE_PREVIEW_KEY);
        table_buf[off + 1] = MANAGE_EXPOSURE_PREVIEW_ON;
        table_buf[off + 2] = MANAGE_EXPOSURE_PREVIEW_VALUES;
        static const char *const focus_keys[FOCUS_SETTINGS] = MANAGE_FOCUS_KEYS;
        for (u32 k = 0; k < FOCUS_SETTINGS; ++k) {
            off = SETTINGS_ENTRY(focus_handle + k);
            table_buf[off] = grm_state_id(focus_keys[k]);
            table_buf[off + 1] = 0;
            table_buf[off + 2] = MANAGE_FOCUS_VALUES;
        }
        off = SETTINGS_ENTRY(utc_offset_handle);
        table_buf[off] = grm_state_id(MANAGE_UTC_OFFSET_KEY);
        table_buf[off + 1] = MANAGE_UTC_OFFSET_OFF;
        table_buf[off + 2] = MANAGE_UTC_OFFSET_VALUES;
        off = SETTINGS_ENTRY(snap_dial_handle);
        table_buf[off] = grm_state_id(MANAGE_SNAP_DIAL_KEY);
        table_buf[off + 1] = 0;
        table_buf[off + 2] = MANAGE_FOCUS_VALUES;
    }
    for (u32 i = 0; i < module_count; ++i)
        for (u32 k = 0; k < MANAGE_ORDER_WORDS; ++k) {
            u32 off = SETTINGS_ENTRY(order_handle + MANAGE_ORDER_WORDS * i + k);
            table_buf[off] = manage_id(i, manage_order_keys[k]);
            table_buf[off + 1] = module_value_order[i][k];
            table_buf[off + 2] = MANAGE_ORDER_LIMIT;
        }
    for (u32 k = 0; k < kept_count; ++k) {
        u32 off = SETTINGS_ENTRY(setting_total + choices + k);
        table_buf[off] = kept_ids[k];
        table_buf[off + 1] = kept_values[k];
        table_buf[off + 2] = 0;
    }
    copy(at(array), (const u8 *)table_buf, 4 * SETTINGS_WORDS(total));
    u32 context_at = array + 4 * SETTINGS_WORDS(total), list_at = context_at;
    for (u32 i = 0; i < module_count; ++i)
        if (module_usable >> i & 1) list_at += 4 * CONTEXT_WORDS(module_use_count[i]);
    u32 effects_list = list_at + 4 * MANAGE_WORDS(module_count);
    u32 services = effects_list + 4 * EFFECT_LIST_WORDS(listed_count);
    u32 data_at = services + 4 * SERVICES_WORDS;
    u32 subscribers = 0;
    for (u32 k = 0; k < SERVICES_WORDS; ++k) store(services + 4 * k, 0);
    /* The entry of the menu component for SYSTEM_READY (runtime/services.h). */
    store(services + SERVICES_CORE_VIEWFINDER, relocated[TAIL_SYMBOL] + CORE_VIEWFINDER);
    services_block = services;
    if (!sync_alias(array, list_at - array)) return STATUS_SYNC;
    module_page_count = module_layer_count = module_filter_count = capabilities_used = capabilities_running = 0;
    module_indicator_count = module_status_icons = module_native_slots = module_legacy_tone_owner = 0;
    /* A color-only module does not load on a monochrome camera, and the
       rows of a color-only setting do not show there. */
    int monochrome = monochrome_camera();
    for (u32 i = 0; i < module_count; ++i) {
        if (!(module_usable >> i & 1) || read_module(i)) continue;
        u32 context = context_at, code_base = code_at, data_base = data_at, data_bytes = module.data_size + module.bss_size;
        context_at += 4 * CONTEXT_WORDS(module_use_count[i]);
        code_at += module.code_size;
        data_at += data_bytes;
        module_needs[i] = 0;
        if (broken >> i & 1) continue;
        u32 failed = 0, own_count = 0, own_uses = 0, layer_count = 0, page_count = 0, tile_count = 0;
        struct grm_setting own[GRM_SETTINGS];
        char own_names[GRM_USES][GRM_NAME + 1];
        struct grm_layer layers[GRM_REGISTRATIONS];
        struct grm_page pages[GRM_REGISTRATIONS];
        struct grm_filter filters[GRM_REGISTRATIONS];
        u32 filter_count = 0, indicator_count = 0, status_icons = 0, native_slots = 0;
        u32 indicators[GRM_REGISTRATIONS];
        const u8 *tiles = 0;
        int status = 0;
        /* The context: its first setting, their count, reserved, then the
           handle of each used setting: a capability of the core, or a
           setting of a module. A setting of another module must be public. */
        u32 use_handles[GRM_USES], points = 0, capabilities = 0;
        store(context, module_first[i]);
        store(context + 4, module_settings[i]);
        store(context + 8, 0);
        for (u32 u = 0; u < module_use_count[i]; ++u) {
            const char *name = module_uses[i][u];
            int optional = name[0] == '?';
            u32 handle = GRM_NO_SETTING;
            /* A capability whose hooks this firmware build lacks
               (dropped_points): an optional use goes without it. */
            int unavailable = 0;
            for (u32 k = 0; k < GRKIT_CORE_SETTING_COUNT && handle == GRM_NO_SETTING && !unavailable; ++k)
                if (text_equal(core_setting_names[k], name + optional)) {
                    if (core_setting_points[k] & dropped_points) { unavailable = 1; continue; }
                    handle = GRKIT_CORE_SETTING_BASE + k;
                    points |= core_setting_points[k];
                    capabilities |= 1U << k;
                }
            for (u32 k = 0; k < setting_total && handle == GRM_NO_SETTING && !unavailable; ++k) {
                u32 owner = setting_module(k);
                if (owner < GRKIT_MODULES_MAX && (broken >> owner & 1)) continue;
                if (text_equal(setting_names[k], name + optional) &&
                    ((setting_flags[k] & GRM_SETTING_PUBLIC) || owner == i)) {
                    handle = k;
                    if (owner != i && owner < GRKIT_MODULES_MAX) module_needs[i] |= 1U << owner;
                }
            }
            if (handle == GRM_NO_SETTING && !optional) {
                status = unavailable ? GRM_POINT_UNAVAILABLE : GRM_MISSING_SETTING;
                failed = u;
            }
            use_handles[u] = handle;
            store(context + 12 + u * 4, handle);
        }
        if (!sync_alias(context, 4 * CONTEXT_WORDS(module_use_count[i]))) return STATUS_SYNC;
        symbols[self].value = context;
        u32 module_flags = 0;
        /* The file itself: module_code gets the code of this module at its link. */
        if (!status) status = grm_module_flags(&module, module.code, &module_flags);
        if (!status && monochrome && (module_flags & GRM_MODULE_COLOR_ONLY)) status = GRM_COLOR_ONLY;
        if (!status) status = grm_module_languages(&module, module.code, &module_languages[i]);
        if (!status) status = grm_link(&module, module_code, module_data, code_base, data_base, symbols, n, &failed);
        if (!status) status = grm_settings(&module, module_code, code_base, own, &own_count, own_names, &own_uses);
        if (!status) status = grm_tiles(&module, module_code, code_base, &tiles, &tile_count);
        if (!status)
            status = grm_registrations(&module, module_code, code_base, own, own_count, own_uses,
                                       layers, &layer_count, pages, &page_count, filters, &filter_count,
                                       GRM_REGISTRATIONS);
        if (!status) indicator_count = grm_indicators(&module, module_code, code_base, indicators);
        for (u32 k = 0; !status && k < indicator_count; ++k) {
            const u8 *p = grm_code_at(&module, module_code, code_base, indicators[k], GRM_INDICATOR);
            u32 placement = grm_word(p + GRM_INDICATOR_PLACEMENT_AT);
            if (placement == GRM_INDICATOR_STATUS_ROW) ++status_icons;
            else {
                u32 bit = 1U << grm_word(p + GRM_INDICATOR_SLOT_AT);
                if ((native_slots | module_native_slots) & bit) {
                    print("GR_MODULE_SLOT_CONFLICT "); print(module.id); print(" image_control\n");
                    status = GRM_BAD_DESCRIPTOR;
                }
                native_slots |= bit;
            }
            u32 n = grm_word(p + GRM_INDICATOR_CONDITION_COUNT_AT);
            if (!module_conditions_valid(i, use_handles, code_base, grm_word(p + GRM_INDICATOR_CONDITIONS_AT), n))
                status = GRM_BAD_DESCRIPTOR;
            if (!module_icon_valid(i, use_handles, code_base, grm_word(p + GRM_INDICATOR_ICON_AT), tile_count))
                status = GRM_BAD_DESCRIPTOR;
        }
        /* The handles of the pages and the layers. A page or a layer of an
           optional used setting that no module has is not registered. A
           page needs a row for each value of a used setting. A page of
           CORE.ASPECT of a module before ABI 2.7 has fewer: the later ratios
           have no row (runtime/modules.h: choice_named). */
        for (u32 k = 0; !status && k < page_count; ++k) {
            pages[k].setting = module_handle(i, use_handles, pages[k].setting);
            /* The core gives the rows of a page of CORE.TONE, CORE.RECIPE, or
               CORE.WIRELESS. */
            u32 core_rows = pages[k].flags & GRM_CHOICE_CORE_ROWS;
            u32 core_page = pages[k].setting == GRKIT_CORE_TONE || pages[k].setting == GRKIT_CORE_RECIPE ||
                pages[k].setting == GRKIT_CORE_WIRELESS;
            /* The rows do not fit the setting: the page is not valid. */
            u32 setting_values = pages[k].setting == GRM_NO_SETTING ? 0 : handle_values(pages[k].setting);
            u32 fewer = pages[k].setting == GRKIT_CORE_ASPECT && pages[k].rows && pages[k].rows < setting_values;
            if (pages[k].setting != GRM_NO_SETTING &&
                (core_rows ? !core_page : setting_values != pages[k].rows && !fewer))
                status = GRM_BAD_DESCRIPTOR;
            /* A settings row of a used setting needs a value text for each
               value of that setting. */
            const u8 *page = grm_code_at(&module, module_code, code_base, pages[k].address, GRM_PAGE);
            if (grm_word(page) >= GRM_PAGE_ICON) {
                u32 icon = grm_word(page + GRM_PAGE_ICON_AT);
                if (icon && !module_icon_valid(i, use_handles, code_base, icon, tile_count)) status = GRM_BAD_DESCRIPTOR;
            }
            u32 rows = page ? grm_word(page + GRM_PAGE_SETTING_ROWS_AT) : 0;
            const u8 *list = rows ? grm_code_at(&module, module_code, code_base, grm_word(page + GRM_PAGE_SETTINGS_AT), rows * GRM_ROW) : 0;
            /* The order of a settings row of a used setting (ABI 2.13)
               lists each of its values once. The abbreviations of a
               settings row (ABI 2.12) have a word for each value of a used
               setting too. */
            u32 row_orders = list && grm_word(page) >= GRM_PAGE_ROW_ORDERS ? grm_word(page + GRM_PAGE_ROW_ORDERS_AT) : 0;
            const u8 *orders = row_orders ? grm_code_at(&module, module_code, code_base, row_orders, rows * 4) : 0;
            u32 row_abbreviations = list && grm_word(page) >= GRM_PAGE_ROW_ABBREVIATIONS ? grm_word(page + GRM_PAGE_ROW_ABBREVIATIONS_AT) : 0;
            const u8 *abbreviations = row_abbreviations ? grm_code_at(&module, module_code, code_base, row_abbreviations, rows * 4) : 0;
            for (u32 r = 1; !status && list && r < rows; ++r) {
                const u8 *row = list + r * GRM_ROW;
                u32 named = grm_word(row + GRM_ROW_SETTING_AT), handle = module_handle(i, use_handles, named);
                if (!(named & GRM_USED) || handle == GRM_NO_SETTING) continue;
                u32 values = handle_values(handle);
                u32 abbreviation = abbreviations ? grm_word(abbreviations + r * 4) : 0;
                u32 order = orders ? grm_word(orders + r * 4) : 0;
                if (!values || values > GRM_SETTING_ROW_VALUES ||
                    (order && !grm_order(&module, module_code, code_base, order, values)) ||
                    !grm_texts(&module, module_code, code_base, grm_word(row + GRM_ROW_VALUES_AT), values * module_languages[i]) ||
                    (abbreviation && !grm_code_at(&module, module_code, code_base, abbreviation, values * 4)))
                    status = GRM_BAD_DESCRIPTOR;
            }
        }
        for (u32 k = 0; !status && k < page_count; ++k)
            if ((pages[k].flags & GRM_PAGE_MENU_ONLY) && pages[k].setting == GRM_NO_SETTING) status = GRM_MISSING_SETTING;
        for (u32 k = 0; !status && k < layer_count; ++k) {
            if (layers[k].setting != GRM_NO_SETTING) {
                layers[k].setting = module_handle(i, use_handles, layers[k].setting);
                if (layers[k].setting == GRM_NO_SETTING) layers[k].paint = 0;
            }
            if (layers[k].descriptor) {
                const u8 *p = grm_code_at(&module, module_code, code_base, layers[k].descriptor, GRM_LAYER_CONDITIONAL);
                if (!module_conditions_valid(i, use_handles, code_base, grm_word(p + GRM_LAYER_CONDITIONS_AT),
                                             grm_word(p + GRM_LAYER_CONDITION_COUNT_AT))) status = GRM_BAD_DESCRIPTOR;
            }
        }
        for (u32 k = 0; !status && k < filter_count; ++k) {
            filters[k].setting = module_handle(i, use_handles, filters[k].setting);
            if (filters[k].setting == GRM_NO_SETTING) filters[k].apply = 0;
            if (filters[k].enabled_by) {
                u32 handle = module_handle(i, use_handles, filters[k].enabled_by - 1);
                if (handle == GRM_NO_SETTING) filters[k].apply = 0;
                else filters[k].enabled_by = handle + 1;
            }
        }
        /* The filters and the native slots need hooks too. */
        u32 later = native_slots ? core_setting_points[CORE_SETTING(GRKIT_CORE_TONE)] : 0;
        for (u32 k = 0; k < filter_count; ++k)
            if (filters[k].apply) later |= POINT_PICTURE_ENCODE;
        if (!status && (later & dropped_points)) status = GRM_POINT_UNAVAILABLE;
        if (!status && (module_layer_count + layer_count > GRKIT_MODULE_LAYERS_MAX ||
                        module_page_count + page_count > GRKIT_MODULE_PAGES_MAX ||
                        module_filter_count + filter_count > GRKIT_MODULE_FILTERS_MAX ||
                        module_indicator_count + indicator_count > GRKIT_INDICATORS_MAX ||
                        module_status_icons + status_icons > GRKIT_STATUS_ICONS_MAX)) status = GRM_NO_ROOM;
        if (status) {
            module_status[i] = (u32)status;
            module_needs[i] = 0;
            for (u32 k = 0; k < module_tile_count[i]; ++k) {
                u32 slot = HOST_ICON_COUNT + count + module_tile_first[i] + k;
                u32 icon = icon_bases[slot / ICONS_PER_CHUNK] + (slot % ICONS_PER_CHUNK) * ICON_STRIDE;
                zero(at(icon), ICON_STRIDE);
            }
            if (status == GRM_MISSING_IMPORT) grm_import_name(&module, failed, module_detail[i], sizeof(module_detail[i]));
            if (status == GRM_MISSING_SETTING && failed < module_use_count[i])
                name_copy(module_detail[i], module_uses[i][failed], length(module_uses[i][failed]));
            print("GR_MODULE_SKIPPED "); print(module.id); print(" "); number((u32)status);
            if (status == GRM_MISSING_IMPORT || status == GRM_MISSING_SETTING) { print(" "); number(failed); }
            print("\n");
            continue;
        }
        copy(at(code_base), module_code, module.code_size);
        for (u32 k = 0; k < layer_count; ++k) if (layers[k].descriptor) {
            const u8 *p = grm_code_at(&module, module_code, code_base, layers[k].descriptor, GRM_LAYER_CONDITIONAL);
            module_conditions_patch(i, use_handles, code_base, grm_word(p + GRM_LAYER_CONDITIONS_AT),
                                    grm_word(p + GRM_LAYER_CONDITION_COUNT_AT));
        }
        for (u32 k = 0; k < indicator_count; ++k) {
            const u8 *p = grm_code_at(&module, module_code, code_base, indicators[k], GRM_INDICATOR);
            u32 n = grm_word(p + GRM_INDICATOR_CONDITION_COUNT_AT), address = grm_word(p + GRM_INDICATOR_CONDITIONS_AT);
            module_conditions_patch(i, use_handles, code_base, address, n);
            module_icon_patch(i, use_handles, code_base, grm_word(p + GRM_INDICATOR_ICON_AT));
        }
        for (u32 k = 0; k < page_count; ++k) {
            const u8 *p = grm_code_at(&module, module_code, code_base, pages[k].address, GRM_PAGE);
            if (grm_word(p) >= GRM_PAGE_ICON && grm_word(p + GRM_PAGE_ICON_AT))
                module_icon_patch(i, use_handles, code_base, grm_word(p + GRM_PAGE_ICON_AT));
            /* The Fn setting of a row gets its absolute handle. Without the
               setting of an optional use, or with fewer than two values, Fn
               on that row opens the settings as on the other rows. */
            if (grm_word(p) >= GRM_PAGE_FN && grm_word(p + GRM_PAGE_FN_VALUE_AT)) {
                u32 handle = module_handle(i, use_handles, grm_word(p + GRM_PAGE_FN_SETTING_AT));
                if (handle == GRM_NO_SETTING || handle_values(handle) < 2) store(pages[k].address + GRM_PAGE_FN_VALUE_AT, 0);
                else store(pages[k].address + GRM_PAGE_FN_SETTING_AT, handle);
            }
        }
        /* The native settings rows of each page get absolute setting handles
           (runtime/modules.h): row 0 the page setting, the others settings of
           the module or used settings. A row of an optional used setting
           that no module has is left out, and so is a row of a color-only
           setting on a monochrome camera. The rows after it move up, each
           with its order (ABI 2.11) and its abbreviations (ABI 2.12). */
        for (u32 k = 0; k < page_count; ++k) {
            u32 rows = word(pages[k].address + GRM_PAGE_SETTING_ROWS_AT), list = word(pages[k].address + GRM_PAGE_SETTINGS_AT), kept = 0;
            u32 orders = word(pages[k].address) >= GRM_PAGE_ROW_ORDERS ? word(pages[k].address + GRM_PAGE_ROW_ORDERS_AT) : 0;
            u32 abbreviations = word(pages[k].address) >= GRM_PAGE_ROW_ABBREVIATIONS ? word(pages[k].address + GRM_PAGE_ROW_ABBREVIATIONS_AT) : 0;
            if (pages[k].setting == GRM_NO_SETTING) continue;
            for (u32 r = 0; r < rows; ++r) {
                u32 row = list + r * GRM_ROW, to = list + kept * GRM_ROW;
                u32 handle = r ? module_handle(i, use_handles, word(row + GRM_ROW_SETTING_AT)) : pages[k].setting;
                if (handle == GRM_NO_SETTING) continue;
                if (r && monochrome && handle < setting_total && (setting_flags[handle] & GRM_SETTING_COLOR_ONLY)) continue;
                for (u32 w = 0; to != row && w < GRM_ROW; w += 4) store(to + w, word(row + w));
                store(to + GRM_ROW_SETTING_AT, handle);
                if (orders && kept != r) store(orders + kept * 4, word(orders + r * 4));
                if (abbreviations && kept != r) store(abbreviations + kept * 4, word(abbreviations + r * 4));
                ++kept;
            }
            if (kept != rows) store(pages[k].address + GRM_PAGE_SETTING_ROWS_AT, kept);
        }
        copy(at(data_base), module_data, module.data_size);
        zero(at(data_base + module.data_size), module.bss_size);
        if (!sync_alias(code_base, module.code_size)) return STATUS_SYNC;
        if (data_bytes && !sync_alias(data_base, data_bytes)) return STATUS_SYNC;
        /* The tiles, in the icon slots after the effect icons. installer.c
           syncs every icon chunk before publishing the patches. */
        for (u32 k = 0; k < tile_count; ++k) {
            u32 slot = HOST_ICON_COUNT + count + module_tile_first[i] + k;
            u32 icon = icon_bases[slot / ICONS_PER_CHUNK] + (slot % ICONS_PER_CHUNK) * ICON_STRIDE;
            icon_header(icon, pixels);
            copy(at(icon + ICON_PIXELS), tiles + k * GRM_TILE_BYTES, GRM_TILE_BYTES);
        }
        /* Module management shows the title of the first page. */
        if (page_count) module_title[i] = word(pages[0].address + GRM_PAGE_TITLE_AT);
        if (tile_count) module_tile[i] = module_tile_first[i];
        /* The pages in load order, and the layers in painting order: a
           layer goes after the layers with the same or a lower order. */
        for (u32 k = 0; k < page_count; ++k) {
            if (pages[k].setting == GRM_NO_SETTING && word(pages[k].address + GRM_PAGE_KIND_AT) != GRM_PAGE_GROUP) continue;
            u32 *entry = module_pages + module_page_count * GRKIT_MODULE_PAGE_WORDS;
            entry[0] = pages[k].address;
            entry[1] = pages[k].setting;
            /* A module without tiles has no tile 0 for its root row. */
            entry[2] = tile_count ? module_tile_first[i] : MANAGE_NO_TILE;
            entry[3] = module_languages[i];
            ++module_page_count;
            points |= POINT_MENU_PAGE;
        }
        for (u32 k = 0; k < layer_count; ++k) {
            if (!layers[k].paint) continue;
            points |= POINT_VIEWFINDER_OVERLAY;
            const u32 entry[4] = {layers[k].paint, layers[k].setting, layers[k].order << 16 | layers[k].flags, layers[k].descriptor};
            insert_sorted(module_layers, &module_layer_count, 4, 2, entry);
        }
        /* The filters in stage order: a filter goes after the filters of the
           same or a lower stage. */
        for (u32 k = 0; k < filter_count; ++k) {
            if (!filters[k].apply) continue;
            points |= POINT_PICTURE_ENCODE;
            const u32 entry[3] = {filters[k].apply, filters[k].enabled_by << 16 | filters[k].setting,
                                  filters[k].stage << 16};
            insert_sorted(module_filters, &module_filter_count, 3, 2, entry);
        }
        for (u32 k = 0; k < indicator_count; ++k) {
            module_indicators[module_indicator_count * 2] = indicators[k];
            module_indicators[module_indicator_count * 2 + 1] = tile_count ? module_tile_first[i] : MANAGE_NO_TILE;
            ++module_indicator_count;
        }
        module_status_icons += status_icons;
        module_native_slots |= native_slots;
        if (indicator_count) points |= POINT_VIEWFINDER_OVERLAY;
        if (native_slots) points |= core_setting_points[CORE_SETTING(GRKIT_CORE_TONE)];
        /* The event subscriber: SYSTEM_READY needs the hook of the
           shooting screen. */
        struct grm_subscriber subscriber;
        if (grm_subscriber(&module, module_code, code_base, &subscriber) == 1 &&
            subscribers < SERVICES_SUBSCRIBERS_MAX) {
            store(services + SERVICES_SUBSCRIBERS + 8 * subscribers, subscriber.handle);
            store(services + SERVICES_SUBSCRIBERS + 8 * subscribers + 4, subscriber.events);
            store(services + SERVICES_SUBSCRIBER_COUNT, ++subscribers);
            if (subscriber.events & SERVICE_EVENT_SYSTEM_READY) points |= POINT_VIEWFINDER_OVERLAY;
        }
        if ((module.abi & 0xffffU) < 2 && (capabilities & GRKIT_CORE_TONE_BIT) && !module_legacy_tone_owner)
            module_legacy_tone_owner = code_base;
        /* The patches of the used capabilities and of the menu. */
        needed_points |= points;
        capabilities_used |= capabilities;
        module_code_from[i] = code_base;
        module_code_to[i] = code_base + module.code_size;
        module_capabilities[i] = capabilities;
        if (!module_stopped(i)) capabilities_running |= capabilities;
        print("GR_MODULE_LOADED "); print(module.id); print(" "); number(code_base); print("\n");
    }
    /* The module list of the Modules page. */
    module_list = list_at;
    store(list_at + MANAGE_COUNT, module_count);
    store(list_at + MANAGE_SETTINGS, setting_total);
    store(list_at + MANAGE_FLAGS, safe_mode ? MANAGE_SAFE_MODE : 0);
    store(list_at + MANAGE_OPEN, 0);
    store(list_at + MANAGE_SWITCH, switch_handle + 1);
    store(list_at + MANAGE_START, start_handle + 1);
    store(list_at + MANAGE_UNIT, unit_handle + 1);
    store(list_at + MANAGE_RAW, raw_handle + 1);
    store(list_at + MANAGE_BATTERY, battery_handle + 1);
    store(list_at + MANAGE_GOODBYE, goodbye_handle + 1);
    store(list_at + MANAGE_GOODBYE_TEXT, goodbye_text_handle + 1);
    store(list_at + MANAGE_PLAYBACK_INFO, playback_info_handle + 1);
    store(list_at + MANAGE_BATTERY_PERCENT, battery_percent_handle + 1);
    store(list_at + MANAGE_KEEP_LOOK, keep_look_handle + 1);
    store(list_at + MANAGE_FOLLOW, follow_handle + 1);
    /* Exposure Preview needs the hooks of the live exposure, which only some
       builds have, and which a relocation can drop. Without them, the module
       list has no handle, so MENU shows no row and the copy stays 0. */
    store(list_at + MANAGE_EXPOSURE_PREVIEW,
          (BUILD_POINTS & ~dropped_points & POINT_LIVE_EXPOSURE) ? exposure_preview_handle + 1 : 0);
    /* Without the AF hooks, no focus setting shows (runtime/menu_settings.h). */
    for (u32 k = 0; k < FOCUS_SETTINGS; ++k)
        store(list_at + MANAGE_LOW_AF + 4U * k, (dropped_points & POINT_FOCUS) ? 0 : focus_handle + k + 1);
    /* The Exif hook of UTC Offset is a hook of the XMP packet of pictures,
       which each start installs (install_modules). */
    store(list_at + MANAGE_UTC_OFFSET, (dropped_points & POINT_PICTURE_XMP) ? 0 : utc_offset_handle + 1);
    /* Snap Dial, as Exposure Preview, shows only with its hooks, and with the
       AF hooks, which give its distance to the lens (runtime/focus.S:
       focus_snap). */
    store(list_at + MANAGE_SNAP_DIAL,
          (~(BUILD_POINTS & ~dropped_points) & (POINT_SNAP_DIAL | POINT_FOCUS)) ? 0 : snap_dial_handle + 1);
    store(list_at + MANAGE_ORDERS, order_handle + 1);
    store(list_at + MANAGE_OVERFLOW, module_overflow);
    for (u32 i = 0; i < module_count; ++i) {
        u32 entry = list_at + MANAGE_HEADER + i * MANAGE_STRIDE, n = 0;
        volatile u16 *name = (volatile u16 *)at(entry + MANAGE_NAME);
        u32 status = module_status[i];
        store(entry + MANAGE_STATUS, status);
        store(entry + MANAGE_TITLE, status ? 0 : module_title[i]);
        store(entry + MANAGE_TILE, status ? MANAGE_NO_TILE : module_tile[i]);
        store(entry + MANAGE_CODE, status ? 0 : module_code_from[i]);
        store(entry + MANAGE_CODE_END, status ? 0 : module_code_to[i]);
        store(entry + MANAGE_USES, status ? 0 : module_capabilities[i]);
        store(entry + MANAGE_LANGUAGES, status ? 0 : module_languages[i]);
        char id[9];
        module_id(i, id);
        for (const char *p = id; *p; ++p) name[n++] = (u16)*p;
        /* An error shows after the name: "NAME (52)". */
        if (status > MANAGE_SAFE) {
            char digits[12]; u32 d = sizeof(digits);
            do { digits[--d] = (char)('0' + status % 10); status /= 10; } while (status);
            name[n++] = ' '; name[n++] = '(';
            while (d < sizeof(digits)) name[n++] = (u16)digits[d++];
            name[n++] = ')';
        }
        while (n < MANAGE_NAME_UNITS) name[n++] = 0;
    }
    if (!sync_alias(list_at, 4 * MANAGE_WORDS(module_count))) return STATUS_SYNC;
    /* The modules that are Off start stopped: the core calls none of their
       code (SERVICES_SUSPENDED). */
    {
        u32 stopped = 0;
        for (u32 i = 0; i < module_count && stopped < SERVICES_SUSPENDED_MAX; ++i) {
            if (module_status[i] || !module_stopped(i)) continue;
            store(services + SERVICES_SUSPENDED + 4 + 8 * stopped, module_code_from[i]);
            store(services + SERVICES_SUSPENDED + 8 + 8 * stopped, module_code_to[i]);
            ++stopped;
        }
        store(services + SERVICES_SUSPENDED, stopped);
    }
    /* The effect list of the GRKit tab of MENU, with the record of each
       installed effect. */
    effect_list = listed_count ? effects_list : 0;
    store(effects_list + EFFECTS_COUNT, listed_count);
    store(effects_list + EFFECTS_SETTINGS, setting_total + MANAGE_PER_MODULE * module_count);
    for (u32 i = 0; i < listed_count; ++i) {
        u32 entry = effects_list + EFFECTS_HEADER + i * EFFECTS_STRIDE, n = 0;
        u8 buf[EFFECTS_STRIDE] __attribute__((aligned(4)));
        u16 *name = (u16 *)(buf + EFFECTS_NAME);
        zero(buf, sizeof buf);
        put32(buf + EFFECTS_STATUS, listed_status[i]);
        put32(buf + EFFECTS_RECORD, listed_record[i]);
        for (; n < CATALOG_EFFECT_NAME_MAX && listed[i][CATALOG_EFFECT_NAME + n]; ++n) name[n] = listed[i][CATALOG_EFFECT_NAME + n];
        copy(at(entry), buf, sizeof buf);
    }
    if (listed_count && !sync_alias(effects_list, 4 * EFFECT_LIST_WORDS(listed_count))) return STATUS_SYNC;
    if (!sync_alias(services, 4 * SERVICES_WORDS)) return STATUS_SYNC;
    return 0;
}
/* Link and copy each usable module: its code at `code` and after, its data
   in the script array `array`. A module that does not link is skipped; its
   memory stays reserved. A setting of a module that does not link is
   missing, also for a module that linked before it. So if a loaded module
   uses a setting of a module that failed, the pass runs again with the
   failed modules kept out. Each new pass has more failed modules, so the
   passes end. The addresses of each module stay the same in each pass.
   The mode dial belongs to the core: its hook and the shooting screen,
   where the dial acts at a start (runtime/mode_dial.h), install with the
   modules, whatever they use and whatever their Enable is. So does the XMP
   packet of pictures, where each module records its settings, also
   without Film Look, the live exposure of Exposure Preview, a setting of
   the core (runtime/manage.h), and the AF hooks of the focus settings
   (runtime/focus.h). */
static int install_modules(u32 code, u32 array, u32 pixels, const u32 *icon_bases)
{
    u32 points = needed_points | POINT_MODE_DIAL | POINT_VIEWFINDER_OVERLAY | POINT_PICTURE_XMP | POINT_LIVE_EXPOSURE | POINT_SNAP_DIAL |
                 POINT_FOCUS;
    u32 broken = 0;
    for (;;) {
        needed_points = points;
        int status = install_pass(code, array, pixels, icon_bases, broken);
        if (status) return status;
        u32 failed = 0, stale = 0;
        for (u32 i = 0; i < module_count; ++i)
            if ((module_usable >> i & 1) && module_status[i]) failed |= 1U << i;
        for (u32 i = 0; i < module_count; ++i)
            if ((module_usable >> i & 1) && !module_status[i] && (module_needs[i] & failed)) stale = 1;
        if (!stale) return 0;
        broken = failed;
    }
}
/* On a camera with a monochrome sensor, a color effect that SCAN listed
   shows in no list (runtime/effects.h: EFFECT_COLOR). Its record keeps its
   place, unused, as INSTALL keeps the layout that SCAN planned. SCAN of the
   next start does not list it (remember_monochrome). */
static void hide_color_effects(void)
{
    if (!monochrome_camera()) return;
    for (u32 i = 0; i < listed_count; ++i) {
        u32 r = listed_record[i];
        if (r == EFFECTS_NO_RECORD || profile_monochrome(profiles[r])) continue;
        listed_status[i] = EFFECT_COLOR;
        listed_record[i] = EFFECTS_NO_RECORD;
    }
}
/* Keep whether the camera has a monochrome sensor for the next SCAN, in
   the value that the settings table at `table` keeps for MONOCHROME_KEY
   (install_plan.h: keep_monochrome). It changes after the baseline of the
   saved values, so the loader saves a change. */
static int remember_monochrome(u32 table)
{
    u32 n = word(table), id = grm_state_id(MONOCHROME_KEY);
    for (u32 k = 0; k < n; ++k) {
        u32 entry = table + 4 * SETTINGS_ENTRY(k);
        if (word(entry) != id) continue;
        store(entry + 4, (u32)monochrome_camera());
        store(entry + 8, 2);
        return sync_alias(entry, 12);
    }
    return 1;
}
#endif
