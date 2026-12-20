#!/usr/bin/env python3
"""Exercise the release app on an isolated X11 display and D-Bus session."""

import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib


WATCHER = "org.kde.StatusNotifierWatcher"
WATCHER_PATH = "/StatusNotifierWatcher"


class Watcher(dbus.service.Object):
    def __init__(self, bus):
        self.name = dbus.service.BusName(WATCHER, bus, do_not_queue=True)
        super().__init__(self.name, WATCHER_PATH)
        self.item = None

    @dbus.service.method(WATCHER, in_signature="s")
    def RegisterStatusNotifierItem(self, service):
        self.item = str(service)

    @dbus.service.method("org.freedesktop.DBus.Properties", in_signature="ss", out_signature="v")
    def Get(self, interface, name):
        if interface == WATCHER and name == "IsStatusNotifierHostRegistered":
            return dbus.Boolean(True)
        raise dbus.exceptions.DBusException("Unknown property")


def xdo(*args):
    return subprocess.run(
        ["xdotool", *args], capture_output=True, text=True, timeout=5, check=False
    ).stdout.strip()


def wait_for(predicate, description, app):
    deadline = time.monotonic() + 15
    context = GLib.MainContext.default()
    while time.monotonic() < deadline:
        while context.pending():
            context.iteration(False)
        result = predicate()
        if result:
            return result
        if app.poll() is not None:
            raise RuntimeError(f"App stopped while waiting for {description}")
        time.sleep(0.1)
    raise RuntimeError(f"Timed out waiting for {description}")


def main():
    if os.environ.get("XDG_SESSION_TYPE") != "x11" or os.environ.get("WAYLAND_DISPLAY"):
        raise RuntimeError("Run under the isolated X11 CI session")
    DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    watcher = Watcher(bus)
    binary = Path(sys.argv[1]).resolve()

    with tempfile.TemporaryDirectory(prefix="todotxt-x11-") as directory:
        config = Path(directory)
        (config / "settings.json").write_text(
            json.dumps({"minimize_to_tray": True, "minimize_on_close": True}),
            encoding="utf-8",
        )
        with subprocess.Popen([binary, "--demo", "--config-dir", config]) as app:
            try:
                def visible():
                    return xdo("search", "--onlyvisible", "--pid", str(app.pid), "--name", "^todotxt.rs$")

                def key(chord):
                    subprocess.run(["xdotool", "key", chord], timeout=5, check=True)

                def tray_call(interface, path, method, *args):
                    subprocess.run(
                        ["gdbus", "call", "--session", "--dest", item, "--object-path",
                         path, "--method", f"{interface}.{method}", *args],
                        timeout=5, check=True, stdout=subprocess.DEVNULL,
                    )

                window = wait_for(visible, "the app window", app)
                item = wait_for(lambda: watcher.item, "tray registration", app)
                print("PASS: X11 window and D-Bus tray registration", flush=True)
                key("ctrl+alt+m")
                wait_for(lambda: not visible(), "global shortcut hide", app)
                tray_call("org.kde.StatusNotifierItem", "/StatusNotifierItem", "Activate", "0", "0")
                wait_for(visible, "tray activation restore", app)
                subprocess.run(["wmctrl", "-ic", hex(int(window))], timeout=5, check=True)
                wait_for(lambda: not visible(), "close to tray", app)
                key("ctrl+alt+m")
                wait_for(visible, "global shortcut restore", app)
                print("PASS: X11 global shortcut, tray restore and close to tray", flush=True)
                key("ctrl+alt+m")
                wait_for(lambda: not visible(), "hide before watcher disconnect", app)
                bus.release_name(WATCHER)
                wait_for(visible, "window recovery after watcher disconnect", app)
                print("PASS: window recovery after tray watcher disconnect", flush=True)
                watcher.item = None
                bus.request_name(WATCHER)
                wait_for(lambda: watcher.item, "tray re-registration", app)
                menu_path = str(dbus.Interface(
                    bus.get_object(item, "/StatusNotifierItem"),
                    "org.freedesktop.DBus.Properties",
                ).Get("org.kde.StatusNotifierItem", "Menu"))
                menu = dbus.Interface(bus.get_object(item, menu_path), "com.canonical.dbusmenu")
                _, layout = menu.GetLayout(0, 1, ["label"])
                exit_id = next(child[0] for child in layout[2] if child[1].get("label") == "Exit")
                menu.Event(exit_id, "clicked", dbus.Int32(0, variant_level=1), dbus.UInt32(0))
                assert app.wait(timeout=10) == 0, "Tray Exit did not quit cleanly"
                print("PASS: tray re-registration and Exit", flush=True)
            finally:
                if app.poll() is None:
                    app.terminate()
                    app.wait(timeout=5)


if __name__ == "__main__":
    main()
