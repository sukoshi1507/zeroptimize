# ZeroOptimize

Reversible memory and power tweaks for the [M5Stack CardputerZero](https://docs.m5stack.com/), in Rust. Same family and look as
[ZeroTag](../zerotag), [ZeroCart](../zerocart) and [ZeroTier](../zerotier) (Famicom frame, Noto fonts, 320x170 software renderer).
French, English, Japanese and Simplified Chinese (F2, shown in the top bar; the choice is kept).

![ZeroOptimize](screenshot/list-en.png)

## What it does
The screen shows the available RAM, swap used, load, CPU clock and temperature, and four tweaks:

| Tweak | What changes | Reboot |
|---|---|---|
| Smaller graphics memory | `gpu_mem` 128 → 64 in `/boot/firmware/config.txt` (the camera may be affected) | yes |
| More active compressed swap | `vm.swappiness` 60 → 100 | no |
| Idle services stopped | avahi, rpcbind, nfs-blkmap, apt-daily, apt-daily-upgrade, man-db timer (an allow-list; your own services are never touched) | no |
| USB adapter may sleep | autosuspend of the USB network adapter 0fe6:9900 (udev rule) | no |

After a change the app waits three seconds and shows the gain in available RAM.

On Gh0st OS 0.6.0 `sudo` cannot give root inside the app sandbox: the app then shows the command to type in the
Terminal for the tweak you chose, and `Enter` checks that it was done. Or turn Isolation off in Settings > Apps.

## Back to stock
Every tweak records what it changed in `/var/lib/zeroptimize/<tweak>` before touching anything.
**Enter** on an ON tweak offers to undo it; **R** puts everything back to stock at once. From a terminal:
`sudo /usr/lib/zeroptimize/zeroptimize-apply <gpu|swap|services|usb> <apply|undo>` `sudo /usr/lib/zeroptimize/zeroptimize-apply all undo` and `sudo /usr/lib/zeroptimize/zeroptimize-apply reboot now`.

## Keys
Up/Down select, Enter apply or undo, R restore all, B reboot the device (asks first), F2 language, Esc exit. Applying asks for your sudo password (typed on the device,
never stored or logged; Enter alone if sudo needs none).

## Build
```sh
mise x rust@stable -- cargo test --release            # host tests (fake /proc, /sys and root helper tree)
mise x rust@stable -- packaging/build-deb.sh          # dist/ZeroOptimize_<version>_rev1_arm64.deb (needs the aarch64 target)
```
`zeroptimize --png out.png [--root DIR]` renders the first frame without a display.

## Credits and licence
MIT. The idea comes from [cardputer-optimize](https://github.com/xnohat/optimize-cardputer-zero); nothing is copied from it:
the tweaks were chosen from measurements on the device and written from scratch.
