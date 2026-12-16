---
default: minor
---

Skip unused JPEG filter work with System Grain. Avoid repeated viewfinder clears when the camera already shows the selected crop.

Module SDK 2.12 adds `enabled_by` to plane filters. Update the camera core and the Grain module together to get the System Grain improvement.
