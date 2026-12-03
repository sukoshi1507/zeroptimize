# Changelog

## 0.1.4

- The top bar shows the language key (`F2`) and the current language.
- The language chosen with `F2` is kept for the next launch (`~/.config/zeroptimize/lang`).

## 0.1.3

- In the Gh0st OS sandbox, where `sudo` cannot give root, no password is asked: the screen shows the command to type
  in the Terminal for the chosen tweak, and Enter checks that it was done.
- Gh0st OS: closing the app (Esc held, SIGTERM) now takes its normal way out, in a few milliseconds.
- The app speaks the Gh0st OS shell link: it pauses cleanly behind other apps, and the screen stays on while a change is made.
- The screen and the keyboard are those the launcher names (`LV_LINUX_FBDEV_DEVICE`, `LV_LINUX_KEYBOARD_DEVICE`), with
  the previous detection as a fallback.
- A quiet app wakes 4 times a second instead of 50, and still answers a key at once.

## 0.1.2

- Fixes the app not starting on a stock Debian image: it asked for `NotoSansCJK-Medium.ttc`, which the `fonts-noto-cjk` package does not ship (only Regular and Bold), and quit at once with nothing on screen. The fonts now fall back from Medium to Bold to Regular, so any Noto Sans CJK file is enough.

## 0.1.1
- Reboot from the app: B asks for confirmation and the sudo password, then restarts the device (useful after the graphics-memory tweak).

## 0.1.0
- First release. Live RAM / swap / load / clock / temperature, four reversible tweaks (graphics memory, swappiness, idle services,
  USB adapter sleep), measured gain in available RAM, back to stock one by one or all at once, French / English / Japanese /
  Simplified Chinese.
