// Generated from crates/grkit-core/src/camera.rs. Do not edit: change the
// cameras there, then run
// GRKIT_UPDATE_GENERATED=1 cargo test -p grkit-core --test generated.

/** The ModeSet file of each camera, and the firmware releases that a
 * runtime build supports, oldest first. */
export const CAMERA_RELEASES = {
  gr3: {
    modeset: '00078350.588',
    releases: [
      { firmware: '2.10', target: 'gr3-2.10' },
      { firmware: '2.20', target: 'gr3-2.10' },
      { firmware: '2.21', target: 'gr3-2.21' },
      { firmware: '2.22', target: 'gr3-2.21' },
    ],
  },
  gr3x: {
    modeset: '00078490.609',
    releases: [
      { firmware: '1.60', target: 'gr3-2.10' },
      { firmware: '1.70', target: 'gr3-2.10' },
      { firmware: '1.71', target: 'gr3-2.21' },
      { firmware: '1.72', target: 'gr3-2.21' },
    ],
  },
  gr4: {
    modeset: '00078560.636',
    releases: [
      { firmware: '1.11', target: 'gr4-1.11' },
      { firmware: '1.20', target: 'gr4-1.20' },
      { firmware: '1.20', target: 'gr4-1.20-0528' },
      { firmware: '1.21', target: 'gr4-1.21' },
    ],
  },
} as const;
