---
default: patch
---

GRKit on the camera does less work in idle live view: it calls the Wi-Fi service and the update check only when they can have work. Before, it called them at each poll and did about ten times the work of GRKit 1.6.6.
