## 1.9.1 (2027-01-02)

### Fixes

- Make Dust & Scratches a module of its own, with an icon on the shooting screen. Your setting, recipes, and user modes keep it. If you update with an app before 1.5.1, add the module on the update page.
- Fix a dark live view in M with ISO Auto while a flash is on and Exposure Preview is On.
- Support GR III 2.22 and GR IIIx 1.72, also for the fast-boot firmware.
- Fix updates from the app on GR IV Monochrome, which the camera refused. Install this version with a computer once; later updates work from the app.
- Fix the app on GR IV Monochrome, which always asked to restart the camera for color looks that the camera cannot use.
- Make Recipes clearer: the GRK list marks a recipe that you changed as Modified, Off is now Default, and Undo is now Restore Previous Settings.
- Fix a recipe that gave no message, and showed as modified, when it uses a module that you removed.
- Stop Undo of a recipe from bringing settings into or out of U1, U2, and U3.
- Fix Undo of a recipe that was updated and applied again, which needed one more press, and the icons of Multi-segment and Center-weighted metering in the details of a recipe.

## 1.9.0 (2026-12-31)

### Features

- Add Film Look to the GRK list of RAW Development, which is now the first row.
- Show each value of the GRK list in the RAW Development preview while the cursor moves over it.
- Add Recipes to the GRK list of RAW Development.
- Show in the live view of M with ISO Auto how dark or bright the picture gets when ISO is at its limit, while Exposure Preview is on.
- Add Softness to Glow: Weak, Medium, or Strong.
- Add Dust & Scratches to Grain: Light, Medium, or Heavy.
- Add Size to Halation: Small, Medium, or Large.
- Move GRKit from Customize Settings to its own tab, the last one in MENU.
- Load up to 16 modules.
- Add Snap Dial to Focus Settings on GR III and GR IIIx: with the focus at Snap or with Full Press Snap on, press the up button and turn the control dial to set the Snap distance.
- Add Wireless Transfer, a module that sends the photos that you reserve on the camera to a computer, with LocalSend over your home Wi-Fi or with AirDrop to a Mac. Add it on the Modules page of the app.

### Fixes

- Fix the camera freeze when Flash has a Top place in ADJ Order.
- Fix the Crop mask staying on the live view after a crop change during a half-press.
- Fix the tones of a film look on GR IV when it follows a monochrome Image Control in RAW Development.
- Fix the GRK list of RAW Development opening Image Control settings on GR IV 1.21.
- Fix the GRK list of RAW Development opening Image Control after Preview.
- Show the current value of each module in the GRK list of RAW Development.
- Fix the cut look name on the Image Control settings of RAW Development.
- Start RAW Development with the effects that the DNG does not record off, and keep the settings on OK when no recipe matches them.
- Fix Flash Exposure by distance on GR IV returning to the camera's exposure when another flash is too close to the subject.
- Flash adds 1/4, 1/8, 1/15, and 1/30 to Slowest Shutter for slow-sync flash, and the setting now applies there on GR III and GR IIIx too.
- Fix the icons of Shading, Clarity, and Filter Effect in the details of a recipe.
- A half-press in ADJ applies the previewed recipe, and MENU asks before Update and tells why a recipe or a setting did not apply.
- Fix the current recipe when several recipes have the same look, and Undo now restores the Fn settings of the look too.
- Open Recipes in ADJ on Save Settings when no recipe matches, so the first recipe no longer looks selected.

## 1.8.2 (2026-12-24)

### Fixes

- Add Vertical Fit to Border, which widens the side borders of a vertical photo to 3:4 or 4:5, so Instagram does not cut the border off.
- Fix changes from the app, which the camera refused after a RAW Development until it restarted.
- Show the GRK row in RAW Development without the Film Look module.
- Fix the name of the Image Control in RAW Development, which was cut off after the GRK list.
- Fix RAW Development, which applied the settings of the first photo after power-on to each later DNG.
- Add Show Icon to Flash, which turns off its icons on the shooting screen.
- Fix the MENU button not closing a menu that was opened before GRKit loaded.
- Mark MOD in ADJ with a red dot while an update waits, and open it on the Update row.
- Add UTC Offset to Shooting Settings, which writes the time zone of the camera clock into each JPEG and DNG.

## 1.8.1 (2026-12-22)

### Fixes

- AF to Snap now keeps a focus distance down to 0.1 m on GR III and 0.18 m on GR IIIx.
- With the fast-boot firmware, GRKit starts at its normal speed from the second start after an update or a first install, and a first start on GR IV no longer waits some seconds.
- Flash on GR IV adds Guide Number and Flash Output, so that Distance sets the exposure for a manual flash other than the GF-2.
- Flash on GR III and GR IIIx adds Flash Output for a flash below its full output, and guide numbers 5, 7, 15, and 18.
- ADJ in movie mode now has Recipes, to apply a recipe or undo it.
- A movie now starts to record when the Film Look has a Shading value other than 0, where the camera before stopped responding to its buttons.
- A recipe and a user mode of the mode dial now set the white balance of movies too, with its shift and color temperature.
- RAW Development on GR IV now opens the Image Control list with 48 or more looks installed, where the camera before turned off.
- With the focus at Snap, AF to Snap now keeps the distance of a touch autofocus, and it no longer takes a wrong distance after the lens moved.
- After a user mode of the mode dial, movies now get back their own Image Control and white balance.

## 1.8.0 (2026-12-18)

### Features

- Set every picture setting of Grain, Glow, Border, and Date Imprint in RAW development, such as the grain size and style, the halation color, the border color, and the date font and position, not only the strength. Each value of these settings has its own icon in the GRK list, a letter or a short word such as L for a large grain or SLD for the Slide style.
- Add Exposure Preview to GRKit Settings: turn it off to keep the live view bright in M and with exposure compensation.
- Add Focus Settings with Low-Light AF, faster AF-C, AF to Snap, and closer Snap distances, and show the focus distance after AF.
- Add a Flash module for GR III and GR IIIx: flash compensation and a guide number for third-party flashes in GF-2 Flash Mode, a darker background, and a slowest shutter speed.
- Add a Flash module to GR IV with flash compensation, flash exposure by distance with an out-of-range warning, a slowest shutter speed, second-curtain sync, and an option that keeps the GF-2 on when the camera turns off.
- Use Film Look on GR IV Monochrome, which lists only the black-and-white looks, and turn a .cube LUT into a monochrome look with `grkit effects mono-lut`.
- Apply the Film Look and the Image Control of recipes and user modes to movies too, and choose the Film Look in ADJ of movie mode, with its preview and Fn adjustments.
- Show and set Guides in movie mode too, over the 16:9 picture.
- Add Update to each recipe in MENU › GRKit › Recipes: it saves the current settings into the recipe and keeps its name.

### Fixes

- Skip unused JPEG filter work with System Grain, and avoid repeated viewfinder clears when the camera already shows the selected crop.
- Fade the color of the Date Imprint over white parts of the picture, as the date of a film camera does.
- Keep Looks, recipes, and settings loading in the app while it lists the photos of a card with many photos.

## 1.7.5 (2026-12-12)

### Fixes

- Fix GRKit not starting after an update over Wi-Fi on an exFAT card, and go back to the version before it when an update does not start.

## 1.7.4 (2026-12-10)

### Fixes

- Keep the phone app connected and loading Film Looks and recipes when the camera starts slowly, such as right after a Wi-Fi update.
- Apply a Crop or aspect ratio change when you release a half-pressed shutter, not while the camera focuses.
- Add Light and Darker masks to Framing and Crop.
- Show recipe changes made on the camera in the phone app right away.

## 1.7.3 (2026-12-07)

### Fixes

- Keep the Film Look in the live view after ADJ shows a Cinema or Hi-Contrast B&W Image Control.
- Keep answering the phone app while the card is slow.
- Make the Battery Percentage digits larger and ringed in the charge color, and show the full title of value pages such as Strength of Grain.
- Start faster on cameras with many Film Looks, with or without the fast-boot firmware, and do less work while live view is idle.
- Turn on Follow Film on the Film Look page to set the grain and halation of a look's film when you choose the look.
- Replace the Film-like grain style with Print and Slide, add a Scarlet halation color, redder than Orange, and keep them in recipes.
- Stop deleted Film Looks from coming back, also after an update, and keep your recipes when the camera cannot read its recipe file.
- After an update over Wi-Fi, update the Film Looks of the earlier GRKit, with their names and covers, instead of showing an unknown source.
- Let the mode dial follow a user mode that you change on the camera, and apply a position that you turn to during startup.
- Keep settings, recipes, the mode dial, Film Looks, and the shutdown picture intact when the power fails while they are being saved.
- Stop saving a recipe when you cancel naming it on the camera.
- Add six Film Looks from spektrafilm: Portra 160, Portra 800, Portra 800 +1, Vision3 50D, Vision3 200T on Vision Premier 2393, and Verita 200D.
- Install only the version shown on the Update row, and ask again when a newer version replaces it.

## 1.7.2 (2026-12-03)

### Fixes

- The battery icon of Battery Percentage fills its inside in white by the charge and shows black digits, so a full battery no longer looks empty.
- Bloom and Halation of Glow have Extra Weak, about half of Weak, listed before Weak.
- The values of a user mode on the Mode Dial page list Save Current Settings last, after On, Off, and the snapshot, so it no longer reads as a question.
- The phone app connects to and updates GRKit on an exFAT card that a Mac wrote, instead of asking to install GRKit 1.7.0 or later.

## 1.7.1 (2026-12-02)

### Fixes

- Crop has a Crop + Frame mode, which crops the photo and shows the frame of the crop in the uncropped live view.
- Color negative Film Looks keep highlight detail up to the camera's white without changing their colors at normal exposure.
- Fn Highlight below 0 now keeps more highlight detail in Film Looks, as it does in Standard, and keeps the color of each look.
- Black-and-white film looks have Partial Color, which keeps one color, red to purple, in Standard, Vivid, or Positive Film colors, on the Fn page and in RAW development.
- The Recipes lists in ADJ and MENU start with Off, which turns off Film Look, Grain, Glow, and the border and sets Standard with Auto white balance.
- The Fn page of the Solarized looks shows only High/Low Key, Sharpness, Partial Color, and Clarity, as on GR IV Monochrome.
- GRKit is in Spanish on a camera set to Español.

## 1.7.0 (2026-11-30)

### Features

- Battery Percentage in Display Settings shows the battery charge as a number in steps of 2 %.
- GRKit installs up to 50 film looks, instead of 40.
- Grain has a Style setting: Film-like adds the colored grain of color negative film, modeled on spektrafilm, and System keeps the camera's grain.
- GR II Positive is the Positive Film of GR II for GR III, GR IIIx, and GR IV, made on the site from your GR II firmware.
- Film Look can unlock the GR IV Monochrome looks, Solarized included, on GR III, GR IIIx, and GR IV.
- With the camera's Wi-Fi on, GRKit is ready for the GRKit phone app (coming soon) to manage film looks, recipes, settings, and updates.

### Fixes

- On GR III and GR IIIx, Cinema Yellow and Cinema Green set Toning in three levels as on GR IV, also in RAW development.
- On GR IV, a crop chosen right after a shot applies once that photo is saved, so changing the crop no longer damages that photo.
- On GR IV, a photo taken just before a crop change records in its metadata the crop it was taken with, not the new crop.
- A film look without a cover of its own shows a gray film box named after it, as the site makes it, instead of GRKit.
- When two film looks have the same code, which recipes use to name a look, GRKit loads only one, so a recipe never applies the other.
- On the fast-boot firmware with an exFAT card, GRKit saves its start cache without damaging the start of another file on the card.
- The labels of the camera's Instant Review menu show in full after a GRKit settings page.
- Photos with a Framing or Crop size now go to GR WORLD as a smaller copy when it asks for resized photos.

## 1.6.6 (2026-11-22)

### Fixes

- Display Settings names its rows Simplified Info. Battery and Effect Icons in Playback.
- Effect Icons in Playback shows the crop of a photo in the place of the camera's crop badge, and no longer repeats Framing.
- Deleting a photo in playback while the detailed information shows no longer stops the camera.
- Effect Icons in Playback shows the settings of a shot that playback opens right after, not those of the photo before it.
- Custom Picture checks the whole of `GRKIT/GOODBYE.JPG` once after the camera starts, so a damaged or cut-off file no longer keeps the camera from turning off, a power-off without a usable picture no longer reads the card, and a new picture applies at the next start.
- A photo keeps its GRKit settings in XMP when playback opens before the camera has saved it.

## 1.6.5 (2026-11-21)

### Fixes

- Shutdown Screen in GRKit Settings shows your own picture when the camera turns off, and Show Text Off hides the text over it.
- GRKit Settings groups its settings in Shooting Settings, Display Settings, and Shutdown Screen, and its switches list On before Off.
- GRKit Info in Playback in Display Settings shows an icon for each GRKit setting of a photo on the first page of the detailed playback information.
- Leaving the name keyboard of Save Settings without OK no longer saves a recipe.
- Photos record their GRKit settings also without Film Look, such as on GR IV Monochrome, so GRKit Info in Playback shows them there too.

## 1.6.4 (2026-11-19)

### Fixes

- In ADJ, OK on a GRKit value returns to the GRKit list instead of closing ADJ, and Left or Right keeps the highlighted value.
- Battery in Simple Display shows the battery icon in the simple display, and Display Settings in GRKit Settings now holds it and Distance Unit.
- With the fast-boot firmware, GRKit loads faster from exFAT cards that a Mac copied files to, and a camera whose fast start fails loads GRKit the normal way from the next power-on.
- Film looks can show the colors of their film box, for color looks only or for all, and each film look can have its own name and cover.
- GRKit uses less processor time while the camera is on and no setting changes, and Grain takes less time for each photo on GR III and GR IIIx.
- Photos record their GRKit settings in XMP, so exiftool and other XMP readers show them.
- RAW development keeps the Framing ratio of a photo that has a Border.
- The RAW development preview keeps the Border color with Shading or Clarity, and puts the Shading vignette in the middle of the picture.
- RAW development starts from the GRKit settings that the DNG records, and has a GRKit row that sets Grain, Glow, Border, and Date for that development only.
- GRKit Settings has Uncropped RAW, which keeps the whole sensor picture in each DNG, and Lightroom and Camera Raw open it with the crop of the shot, which they can undo.

## 1.6.3 (2026-11-17)

### Fixes

- Color covers shows the packaging colors of each film look on the shelf and writes them onto the card.
- Import a Lightroom .xmp preset as a film look, and optionally add a recipe with its exposure, grain, and white balance.

## 1.6.2 (2026-11-15)

### Fixes

- With a border, the review after a cropped shot shows the border at once, and the picture stays in place when playback opens.
- The crop badge in the live view looks the same for each focal length.
- Order in the MENU page of Film Look, Recipes, Framing, Guides, and Date Imprint sets the order of their choices in ADJ.

## 1.6.1 (2026-11-14)

### Fixes

- Bordered photos now show at once and without a shift in playback, and GR IV shows the border in the review after a shot.
- Crop now works with every aspect and Framing ratio, and in-camera RAW development keeps the 40 and 70 mm crops (57 and 100 mm on GR IIIx).
- Film looks that you uncheck on the site no longer load on the camera after you copy the new package.
- Framing adds a 3:4 ratio for vertical half-frame photos.
- GRKit installs again on GR IV 1.11 cameras that stopped with error 47.
- The camera's own grid lines hide while GRKit draws in the live view, and Guides place the dynamic symmetry lines of XPan and 2.35:1 correctly.
- Mode Dial turns GRKit on or off at P, Av, Tv, M, and Sn (GR IV) separately.
- Saving a user mode no longer clears another one on GR III, and saving it again in the camera menu now drops its GRKit look.
- ADJ previews the recipe under the cursor in the live view, and Undo restores every camera setting that a recipe changed.

## 1.6.0 (2026-11-13)

### Features

- ADJ Order, now in GRKit Settings, can give up to four modules their own entry in the ADJ toolbar before GRKit, or hide a module from ADJ while it keeps working.
- The new Border module adds a thin, wide, or instant-style white or black border around each photo and keeps the full photo.
- The new Crop module crops photos to 35, 40, 50, or 70 mm, with a live view and a crop badge to match.
- Distance Unit in GRKit Settings of the GRKit section of MENU shows the Snap focus distances and the manual focus scale in meters or in feet.
- Enable at Start in GRKit Settings of the GRKit section of MENU decides whether GRKit is on after each start: On, Off, or Keep Last.
- The GRKit section of MENU shows GRKit Settings, with Mode Dial and ADJ Order, right after Enable GRKit, then Recipes and the other modules, and MENU returns to the row that you came from.
- U1, U2, and U3 of the mode dial can save your camera and GRKit settings together, and P/Av/Tv/M can run without GRKit; set them up in MENU.
- View on the page of a recipe in MENU shows its settings with icons, ADJ shows them at the left of the live view while the cursor is on the recipe, and the tile of each recipe in ADJ shows the abbreviation of its name.
- Recipes save a look on the camera, or bring recipes from the site, and switch Film Look or Image Control, grain, glow, white balance, the correction and exposure settings, and the border in one step in ADJ, with Undo; MENU lists, applies, renames, and deletes them.

### Fixes

- Shared settings now save while a U1, U2, or U3 snapshot is active. Temporary edits in that snapshot remain separate.

## 1.5.6 (2026-11-11)

### Fixes

- The print film looks keep more color in highlights, and saturated colors change more smoothly from one hue to the next.
- Bloom and Halation glow evenly around screens and other large bright areas at Strong, and sit centered on their light at every strength.
- Instax is no longer brighter than the meter reading, so its highlights keep more detail.
- A half-press after you select a built-in Image Control in ADJ now replaces the GRKit Film Look, as OK does.
- In live view, the GRKit icons move next to the camera's own information in the same row, so they no longer cover the dial guide of Snap mode on GR IV.

## 1.5.5 (2026-11-10)

### Fixes

- ADJ keeps opening where it closed last time after each power-off, not only after the first one.
- With the fast-boot firmware, GRKit also loads faster from cards larger than 32 GB.
- GRKit and the fast-boot firmware support GR III 2.21, GR IIIx 1.71, GR IV 1.21, and GR IV Monochrome 1.11.
- Date Imprint, Bloom, Halation, and Grain get a Show Icon setting, as Framing has, to hide their icon in live view.
- In live view, the GRKit icons show at the right of the second row, so they no longer cover the white balance shift.

## 1.5.4 (2026-11-10)

### Fixes

- ADJ opens on GRKit after power-off when ADJ closed there last time, and on the same module row.
- With the fast-boot firmware, GRKit reads fewer files at each start, so it loads faster.

## 1.5.3 (2026-11-09)

### Fixes

- GRKit loads faster after power-on, most with the fast-boot firmware.

## 1.5.2 (2026-11-08)

### Fixes

- With the fast-boot firmware, GRKit still loads when the fast start fails, instead of showing an error.
- Guides adds a golden spiral and dynamic symmetry, and in ADJ, Fn turns the spiral to the next corner.

## 1.5.1 (2026-11-07)

### Fixes

- Bloom and Halation at Strong now glow visibly around lamps indoors and at dusk.
- In in-camera RAW Development, Fn on a Film Look adjusts its settings for that picture, as it does for a native Image Control.
- On the site, Edit changes the name and the icon of an imported LUT film look, without a new import.

## 1.5.0 (2026-11-06)

### Features

- With the optional fast-boot firmware, which grkit.app makes from the official firmware, GRKit loads soon after power-on.

### Fixes

- With Bloom and Halation both on, bright areas such as a sky or a screen no longer show rectangular patches with some Film Looks.

## 1.4.4 (2026-11-06)

### Fixes

- Photos with a Film Look now use the Shading and Clarity of its Fn adjustments, and no longer take the Shading, Clarity, or grain of the native Image Control, such as the grain of Hi-Contrast B&W.

## 1.4.3 (2026-11-05)

### Fixes

- On GR IV, MENU on the Glow page after Bloom or Halation returns to the GRKit section instead of playback.

## 1.4.2 (2026-11-05)

### Fixes

- In ADJ, Glow shows its name before its value, for example "Glow: Off", as the other modules do.
- Choose the color of Halation: Red, Orange, Gold, or White.
- GR IV Monochrome no longer loads Film Look, whose effects are made for color sensors.

## 1.4.1 (2026-11-04)

### Fixes

- Photos with Grain or Date Imprint save faster, most of all upright date stamps on portrait photos.
- In Guides Only mode, guides now line up with the composition frame instead of crossing the dark area outside it.

## 1.4.0 (2026-11-04)

### Features

- Add the Fujicolor C200, UltraMax 400, and Provia 100F film looks, and Cinema Yellow and Cinema Green from GR IV firmware for GR III and GR IIIx.
- Add a Guides Only mode for composition without cropping photos, with guides that also follow the camera’s native aspect ratio.
- Add Bloom and Halation to JPEG photos, with separate strength controls and the option to use both effects together.
- Write the name of the film look into each JPEG as a keyword, so that Lightroom and other photo catalogs can find photos by look.
- In-camera RAW development and Resize keep the framing and film look, and RAW development keeps the capture date and can apply another film look or Framing ratio.
- Show the Framing ratio, Date Imprint format, Grain, Bloom, and Halation in the viewfinder, with clearer Date Imprint, Glow, and Grain icons in ADJ.

### Fixes

- Fix missing composition guides after aspect ratio changes and preserve native RAW framing and digital crop settings when cropping JPEG photos.
- Make date stamps more reliable when photos are saved.

## 1.3.5 (2026-10-31)

### Fixes

- The exposure box of ISO Setting no longer stays over GRKit in ADJ.
- In ADJ, a touch on a GRKit row now selects it as on a native entry, and no longer changes the setting that was selected before GRKit, such as Outdoor View Setting.
- GRKit installs up to 40 effects, instead of 20, Film Stock and Options in MENU list all of them, and Film Look in ADJ scrolls through them as a native list.
- On GR IV 1.20, GR IV HDF 1.20, and GR IV Monochrome, the Fn adjustments of an effect change its own Shading and Clarity, and no longer change the Shading of the native Standard.
- Enable GRKit, a switch in the GRKit section of MENU and in ADJ, turns all modules off and on again at once, and keeps the settings of each module.
- While Film Look is off, the viewfinder shows the native Image Control icon, and turning Framing on or off changes the crop of the next picture at once.

## 1.3.4 (2026-10-30)

### Fixes

- ADJ opens as usual again after the Fn adjustments page was left for playback or MENU.
- In MENU, a module settings page shows its whole title, and ADJ Order lists only the modules that ADJ shows.
- On GR IV, a photo in an aspect ratio set in the camera menu keeps its full size, where a saved Framing ratio of 5:4, 1:1, or 7:6 cropped it.
- The camera no longer stops when a MENU item with its own list, such as ISO Setting, was opened before GRKit loaded and is opened again after it loads.

## 1.3.3 (2026-10-29)

### Fixes

- The Fn adjustments of a Film Look effect stay on screen after a half-press, where they showed and changed the native Image Control settings.
- GRKit loads again on every start with a new card, after an update, and with cards that macOS copied files to, where 1.3.1 and 1.3.2 could miss GRK, Film Look, or effects.

## 1.3.2 (2026-10-29)

### Fixes

- The viewfinder shows DATE while Date Imprint is on.
- Framing has a 7:6 ratio, the 6x7 frame of medium-format film.
- Grain has an Extra Strong level, half again as strong as Strong.
- The histogram reaches its right edge and shows the clipping line again while a Film Look effect is on.
- GRKit is in Korean on a camera set to 한국어, and on grkit.app and in its guides, and a module built for an earlier GRKit must be built again with a Korean text file.
- GRKit loads again on the first starts with a new card or after an update, where 1.3.1 could stop with no GRK in ADJ.

## 1.3.1 (2026-10-28)

### Fixes

- GRKit now loads in about 40% less time after power-on on GR III and GR IIIx, and in about half the time on GR IV.
- On GR III and GR IIIx, medium and large grain no longer make the camera slow to save a photo, open playback, or turn off.
- GRKit holds up to 10 modules, and ADJ Order lists all of them in one MENU row.

## 1.3.0 (2026-10-27)

### Features

- Updates keep your settings and effects: delete the old SCRIPT folder and copy the new one, or update on grkit.app, which also keeps those of GRKit 1.2.
- Date Imprint has a Position setting: Upright keeps the date at the bottom right of vertical photos.
- Image Control in GRKit is now called Film Look.
- Framing keeps a 3:2 viewfinder for every ratio, and can show a black mask or frame lines and hide its label.
- Grain has a Size setting: Auto (by ISO), Small, Medium, or Large.
- Guides can be white or yellow, opaque, and shown while DISP hides the camera information.
- All GRKit settings are now in MENU, at the end of the Customize tab, where you turn features and their options on or off at once.
- In Chrome or Edge on a computer, grkit.app installs, updates, and uninstalls GRKit directly on the SD card.

### Fixes

- The highlight warning shows the brightest areas again while a Film Look effect is on.

## 1.2.1 (2026-10-24)

### Fixes

- Packages add the Ektachrome E100, Eterna 500T, Instax, Double-X 5222, and HP5 Plus 400 effects, and no longer include Portra 160, EXR 200T, and FP-100C.
- Framing offers XPan, 2.35:1, 16:9, 4:3, 5:4, and 1:1 on every camera, and uses the camera's own aspect ratio where it has one.
- GR IV Monochrome firmware 1.10 is supported as experimental, with the GR IV package.
- One GR IV package installs on firmware 1.11 and 1.20, and the 1.20 firmware that GR IV 30th Anniversary Edition cameras have from the factory is supported as experimental.
- The live view builds the curves of an effect only when they change, Framing does less work to draw the area outside the photo, and GRKit saves menu selections to the card only after they stop changing, so the camera uses less power.
- The shooting screen shows GRKit for a few seconds when GRKit has loaded.
- Menu icons, effect icons, and the Framing label use Roboto Condensed, which looks like the camera's own text.
- Vision3 500T now looks like the film printed on photo paper and scanned, as CineStill 800T is, and the motion picture print version is removed (Eterna 500T gives that look; delete `SCRIPT/PLUGINS/EFFECTS/1A3DC043.GRF` from the card if the menu shows Vision3 500T twice).

## 1.2.0 (2026-10-22)

### Features

- OK on Date Imprint in the GRK menu opens its settings, where Date Look selects the digits of the date imprint: the classic seven-segment digits, the dot matrix of the GR1s, or the digits of the GR II.
- Color film looks and imported LUTs follow their source more closely with the camera's hue-sector color stage, in photos and in the viewfinder.
- Fn on the Image Control row of the GRK menu opens the adjustments of the selected effect.
- GR III and GR III HDF firmware 2.20 and GR IIIx and GR IIIx HDF firmware 1.70 are supported as experimental, with the same package as 2.10 and 1.60.
- GR IV and GR IV HDF firmware 1.20 are supported as experimental, with a package of their own.

### Fixes

- Guides draw 2-pixel lines in the color of the native grid guide, at the positions of the native thirds.
- GRKit starts 2 seconds later after power-on, which avoids a stop of the camera when the script talks to the camera before it is ready.
- Playback shows the Fn adjustments of the effect that took the photo, not the parameters of the camera's Image Control setting.
- The date stamp is white on monochrome pictures, including the camera's monochrome Image Control types and GR IV Monochrome.

## 1.1.1 (2026-10-21)

### Fixes

- On another build of firmware 1.11, GR IV and GR IV HDF no longer stop when GRKit loads.
- The GRK icon in the ADJ toolbar has the size of the native toolbar icons.
- Guides hide while DISP hides the live-view information, and the Framing ratio label shows only with the full display.
- The GRKit menu icons have the size of the native list icons, and their text keeps clear of the frame.

## 1.1.0 (2026-10-20)

### Features

- Left and Right on a GRKit page move to the next ADJ entry, as they do on the GRKit root.
- OK or an ADJ press on a GRKit page selects the highlighted row and closes ADJ.
- GRKit opens on the row that was last used, and ADJ opens on GRKit if ADJ closed while GRKit was open.
- GRKit in ADJ shows all of its rows and scrolls a long page one row at a time, as a native ADJ entry does.
- Add a Date Stamp style with the day first and the time: `D M 'YY  H:MM`.
- Add a Guides style that shows the thirds grid and the center cross together.

### Fixes

- The About row of the GRKit menu shows a VER icon, so the GRKit root shows only one GRK icon.
- An ADJ press or one MENU press on the GRKit root closes ADJ.
- GR IV and GR IV HDF install effects from an exFAT card with long file names, such as the `._` files that macOS writes.
- On another build of firmware 1.11, GR IV and GR IV HDF install GRKit, or stop with status 47 and list missing addresses in `INSTALL.ERR`.
- The camera runtime has room for more plugins, and saved selections, Fn adjustments, and effects keep working after the update.

## 1.0.1 (2026-10-19)

### Fixes

- Show the film numbers 5219, 5207, and 5293 on the icons of Vision3 500T, Vision3 250D, and EXR 200T, in the camera menu, the viewfinder, and playback.
- Remove the experimental label from GR IV and GR IV HDF firmware 1.11, after a user tested GRKit on a GR IV.
- Support RICOH GR III HDF and GR IIIx HDF. They run the GR III 2.10 and GR IIIx 1.60 firmware and use the same packages, and the site shows each with its base camera.
- Draw the film icons on the site with web fonts, so they stay sharp. The camera keeps its 40 x 40 pixel icons.
- Show the film number under the name of each motion picture and aerial film look on the site, for example "5219 · 2393 print" under Vision3 500T.

## 1.0.0 (2026-10-19)

### Features

- Add GRK, a sixth entry of ADJ mode, with five modules: Image Control, Framing, Guides, Date Stamp, and Grain.
- Add 16 film looks to Image Control, with film cover icons and a live-view preview.
- Adjust each film look with Fn. The adjustments stay with that look and do not change the native Image Control settings.
- Show the GRKit version in the last row of GRK.
- Support RICOH GR III firmware 2.10 and GR IIIx firmware 1.60. GR IV and GR IV HDF firmware 1.11 support is experimental.
- Add the GRKit site, which builds a package in the browser from the selected camera, modules, and effects.
- Preview the effects on a GR IIIx sample or on your own DNG. The site develops the RAW data in the browser.
- Show the camera menu, the site, and the guides in English, Simplified Chinese, Traditional Chinese, and Japanese.
