# Mono LUT Live for GR IV Monochrome

This opt-in module exposes custom tone curves in live view and JPEG capture. It uses the existing `CORE.TONE` capability. Use a GR IV Monochrome GRKit package and select Standard Image Control on the camera.

1. Build the module with `grkit module build --dir examples/mono-lut --out MONOPREV.GRM`.
2. Copy `MONOPREV.GRM` to `GRKIT/MODULES` on the SD card.
3. Run `grkit effects mono-lut --lut my-look.cube --out /path/to/SD/GRKIT/EFFECTS` on the computer. Choose a camera label with `--name` if the LUT title is longer than 16 ASCII characters.
4. Restart the camera and select the look from **ADJ → GRK → Mono LUT Live**. `GRKIT/REPORT.TXT` lists the module and the loaded effects.

The command accepts display-referred 1D and 3D `.cube` or `.cub` files for the camera's Standard rendering. It samples neutral input and reduces the output to one luminance curve. Grain and other camera settings can be stored in a GRKit recipe. Normal boot and Fast Boot both read the prepared GRF from `GRKIT/EFFECTS`.

To update a LUT while keeping recipes linked to it, keep the same input filename, generate the GRF in a separate directory, and replace the old GRF of the same name on the card. If the prototype saw a FAT short alias or the LUT was renamed, pass `--id` with the existing effect ID. The command creates a new file to avoid overwriting an existing profile.
