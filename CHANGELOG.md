# Changelog

## 0.1.2

- Fixes the app not starting on a stock Debian image: it asked for `NotoSansCJK-Medium.ttc`, which the `fonts-noto-cjk` package does not ship (only Regular and Bold), and quit at once with nothing on screen. The fonts now fall back from Medium to Bold to Regular, so any Noto Sans CJK file is enough.

## 0.1.1
- Reboot from the app: B asks for confirmation and the sudo password, then restarts the device (useful after the graphics-memory tweak).

## 0.1.0
- First release. Live RAM / swap / load / clock / temperature, four reversible tweaks (graphics memory, swappiness, idle services,
  USB adapter sleep), measured gain in available RAM, back to stock one by one or all at once, French / English / Japanese /
  Simplified Chinese.
