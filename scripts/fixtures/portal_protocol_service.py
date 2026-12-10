"""CI-only mock XDG portal over a real, private D-Bus session.

Only synthetic fixtures. This is a protocol integration test, not an actual
GNOME/KDE/Windows file chooser or visual desktop test.
"""
import os
import pathlib
import re
import sys

import dbus
import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

assert os.environ.get("GITHUB_ACTIONS") == "true"
assert os.environ.get("ABT_ISOLATED_PORTAL_TEST") == "1"
root = pathlib.Path(os.environ["ABT_PORTAL_ROOT"]).resolve()
temp = pathlib.Path(os.environ["RUNNER_TEMP"]).resolve()
assert root.parent == temp and root.name.startswith("abt-portal-")
assert pathlib.Path.home().resolve() == root / "home"
assert os.environ["XDG_RUNTIME_DIR"] == str(root / "runtime")
assert os.environ.get("DBUS_SESSION_BUS_ADDRESS", "").startswith("unix:")
assert not os.environ.get("DISPLAY") and not os.environ.get("WAYLAND_DISPLAY")

PORTAL = "org.freedesktop.portal.Desktop"
CHOOSER = "org.freedesktop.portal.FileChooser"
SETTINGS = "org.freedesktop.portal.Settings"
PROPERTIES = "org.freedesktop.DBus.Properties"
REQUEST = "org.freedesktop.portal.Request"
APPEARANCE = "org.freedesktop.appearance"
DESKTOP = "/org/freedesktop/portal/desktop"
DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
name = dbus.service.BusName(PORTAL, bus=bus, do_not_queue=True)


class Pending(dbus.service.Object):
    @dbus.service.signal(REQUEST, signature="ua{sv}")
    def Response(self, code, results):
        pass

    @dbus.service.method(REQUEST, in_signature="", out_signature="")
    def Close(self):
        self.remove_from_connection()


class Portal(dbus.service.Object):
    def __init__(self):
        super().__init__(name, DESKTOP)
        self.pending = []
        self.scheme = 1
        self.scheduled = False

    @dbus.service.method(PROPERTIES, in_signature="ss", out_signature="v")
    def Get(self, interface, prop):
        if prop == "version" and interface in (CHOOSER, SETTINGS):
            return dbus.UInt32(4 if interface == CHOOSER else 2)
        raise dbus.exceptions.DBusException("Unsupported property")

    @dbus.service.method(PROPERTIES, in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        if interface in (CHOOSER, SETTINGS):
            return dbus.Dictionary({"version": dbus.UInt32(4 if interface == CHOOSER else 2)}, signature="sv")
        return dbus.Dictionary({}, signature="sv")

    @dbus.service.signal(SETTINGS, signature="ssv")
    def SettingChanged(self, namespace, key, value):
        pass

    def change_theme(self):
        self.scheme = 2
        self.SettingChanged(APPEARANCE, "color-scheme", dbus.UInt32(2, variant_level=1))
        print("ABT-PORTAL-THEME-SIGNAL light", flush=True)
        return False

    @dbus.service.method(SETTINGS, in_signature="ss", out_signature="v")
    def Read(self, namespace, key):
        assert namespace == APPEARANCE and key == "color-scheme"
        print("ABT-PORTAL-THEME-READ nested-variant", flush=True)
        if not self.scheduled:
            self.scheduled = True
            GLib.timeout_add(400, self.change_theme)
        # Deprecated Read has a variant nested inside a variant.
        return dbus.UInt32(self.scheme, variant_level=2)

    def select(self, method, title, options, sender):
        expected = {
            "ABT pick one": ("open", False, False, ["first book.pdf"]),
            "ABT pick multiple": ("open", True, False, ["first book.pdf", "sách thử.pdf"]),
            "ABT pick folder": ("open", False, True, ["selected folder"]),
            "ABT save": ("save", False, False, ["translated book.pdf"]),
            "ABT cancel": ("open", False, False, []),
        }
        assert title in expected, "unexpected chooser request"
        kind, multi, directory, files = expected[title]
        assert method == kind
        assert bool(options.get("multiple", False)) == multi
        assert bool(options.get("directory", False)) == directory
        if kind == "save":
            assert str(options.get("current_name", "")) == "translated book.pdf"
        token = str(options.get("handle_token", "abt_fixture_" + str(len(self.pending))))
        assert re.fullmatch(r"[A-Za-z0-9_]+", token)
        assert sender and sender.startswith(":")
        caller = sender[1:].replace(".", "_")
        handle = "/org/freedesktop/portal/desktop/request/" + caller + "/" + token
        request = Pending(name, handle)
        self.pending.append(request)
        result = dbus.Dictionary({}, signature="sv")
        if files:
            result["uris"] = dbus.Array([(root / "files" / f).as_uri() for f in files], signature="s")
        code = 0 if files else 1
        def respond():
            request.Response(dbus.UInt32(code), result)
            print("ABT-PORTAL-RESPONSE", title, code, flush=True)
            return False
        # The client subscribes to the request signal after receiving its handle.
        GLib.timeout_add(250, respond)
        return dbus.ObjectPath(handle)

    @dbus.service.method(CHOOSER, in_signature="ssa{sv}", out_signature="o", sender_keyword="sender")
    def OpenFile(self, parent, title, options, sender=None):
        return self.select("open", str(title), options, sender)

    @dbus.service.method(CHOOSER, in_signature="ssa{sv}", out_signature="o", sender_keyword="sender")
    def SaveFile(self, parent, title, options, sender=None):
        return self.select("save", str(title), options, sender)


portal = Portal()
(root / "ready").write_text("ready\n", encoding="utf-8")
GLib.MainLoop().run()
