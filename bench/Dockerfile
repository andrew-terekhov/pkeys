# labwc without a screen, and real apps to type into
FROM archlinux:base
RUN pacman -Syu --noconfirm --needed labwc grim wlr-randr python foot xorg-xwayland xterm gtk3 python-gobject \
    qt6-wayland python-pyqt6 firefox noto-fonts ttf-dejavu && pacman -Scc --noconfirm
# With its capability labwc doesn't start in a container.
RUN setcap -r /usr/bin/labwc; true
