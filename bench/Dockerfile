# gputube-bench (headless labwc, grim, vptr) with real apps to type into
FROM gputube-bench
RUN pacman -Syu --noconfirm --needed foot xorg-xwayland xterm gtk3 gtk4 python-gobject qt6-wayland python-pyqt6 firefox wev && setcap -r /usr/bin/labwc; true
