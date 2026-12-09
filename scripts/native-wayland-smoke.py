"""Read-only CI smoke: actual CPU desktop on an isolated Weston Wayland server."""
import json
import os
import pathlib
import re
import signal
import subprocess
import tempfile
import time

assert os.environ.get("GITHUB_ACTIONS") == "true"
assert os.environ.get("RUNNER_OS") == "Linux"
assert os.environ.get("ABT_GUI_FONT_MODE") == "combined"
root = pathlib.Path.cwd()
assert root == pathlib.Path(os.environ["GITHUB_WORKSPACE"]).resolve()
lock = root / "Cargo.lock"
import hashlib
assert hashlib.sha256(lock.read_bytes()).hexdigest() == "b6f270566568e866aa86747dc1be260cdcec2755a5497e7748fee29dedeb548b"
# Accept the two object-id separators used by different libwayland versions.
SEP = r"[#@]"
TITLE = "AI Book Translator"

def obj(kind, ident):
    return re.escape(kind) + SEP + str(ident)

def request(trace, kind, ident, name, args="", offset=0):
    return re.search(obj(kind, ident) + r"\." + name + r"\(" + args, trace[offset:])

def attached_commit(trace, surface, offset):
    tail = trace[offset:]
    attach = request(tail, "wl_surface", surface, "attach", r"wl_buffer" + SEP + r"\d+\s*,")
    if attach is None:
        return False
    commit = request(tail, "wl_surface", surface, "commit", r"\)", offset=attach.end())
    return commit is not None

def evidence(trace):
    # Follow actual object relationships; do not count unrelated decoration or
    # initial null-buffer commits as proof that the main application rendered.
    for m in re.finditer(r"xdg_wm_base" + SEP + r"\d+\.get_xdg_surface\("
                         r"(?:new id )?xdg_surface" + SEP + r"(\d+),\s*wl_surface" + SEP + r"(\d+)\)", trace):
        xdg, surface = m.groups()
        tail = trace[m.end():]
        top = request(tail, "xdg_surface", xdg, "get_toplevel",
                      r"(?:new id )?xdg_toplevel" + SEP + r"(\d+)\)")
        if top is None:
            continue
        toplevel = top.group(1)
        title = request(tail, "xdg_toplevel", toplevel, "set_title", re.escape('"' + TITLE + '"') + r"\)")
        ack = request(tail, "xdg_surface", xdg, "ack_configure", r"\d+\)")
        if title is None or ack is None or not attached_commit(tail, surface, ack.end()):
            continue
        # Weston desktop shell should cause Winit's client-side decorations.
        # Require an actual attached/committed child of this particular surface.
        children = []
        for child in re.finditer(r"wl_subcompositor" + SEP + r"\d+\.get_subsurface\("
                                 r"(?:new id )?wl_subsurface" + SEP + r"\d+,\s*wl_surface" + SEP + r"(\d+),\s*"
                                 + obj("wl_surface", surface) + r"\)", tail):
            if attached_commit(tail, child.group(1), child.end()):
                children.append(child.group(1))
        if children:
            return {"main_surface": surface, "xdg_surface": xdg,
                    "toplevel": toplevel, "decoration_surfaces": sorted(set(children))}
    return None

# Positive and negative parser controls: unrelated surface, missing configure,
# missing decoration, wrong title, and null-buffer-only commit must not pass.
fixture = '''
-> xdg_wm_base#3.get_xdg_surface(new id xdg_surface#4, wl_surface#5)
-> xdg_surface#4.get_toplevel(new id xdg_toplevel#6)
-> xdg_toplevel#6.set_title("AI Book Translator")
-> wl_subcompositor#7.get_subsurface(new id wl_subsurface#8, wl_surface#9, wl_surface#5)
-> xdg_surface#4.ack_configure(12)
-> wl_surface#5.attach(wl_buffer#10, 0, 0)
-> wl_surface#5.commit()
-> wl_surface#9.attach(wl_buffer#11, 0, 0)
-> wl_surface#9.commit()
'''
assert evidence(fixture) is not None
assert evidence(fixture.replace("#", "@")) is not None
for bad in (
    fixture.replace("ack_configure(12)", "invalid(12)"),
    fixture.replace("AI Book Translator", "unrelated"),
    fixture.replace("wl_surface#5.attach(wl_buffer#10", "wl_surface#13.attach(wl_buffer#10"),
    fixture.replace("wl_surface#5.attach(wl_buffer#10", "wl_surface#5.attach(nil"),
    fixture.replace("wl_surface#9.commit()", "wl_surface#13.commit()"),
    fixture.replace("wl_surface#9, wl_surface#5", "wl_surface#9, wl_surface#13"),
):
    assert evidence(bad) is None
print("ABT-WAYLAND-TRACE-PARSER-PASS")

def stop(process):
    if process is None:
        return
    # Only terminate the process group created by this fixture.
    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        pass
    try:
        process.wait(timeout=8)
    except subprocess.TimeoutExpired:
        try:
            os.killpg(process.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
        process.wait(timeout=8)

meta = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--format-version", "1"], timeout=180))
binary = pathlib.Path(meta["target_directory"]) / "debug/translator-desktop"
assert binary.is_file()
assert os.environ.get("DBUS_SESSION_BUS_ADDRESS"), "run within a private dbus-run-session"
with tempfile.TemporaryDirectory(prefix="abt-wayland-") as tmp:
    sandbox = pathlib.Path(tmp)
    for name in ("home", "cache", "config", "runtime", "data", "data/work"):
        (sandbox / name).mkdir(mode=0o700)
    # No real display, credentials, book library or inherited provider variables.
    env = {k: os.environ[k] for k in ("PATH", "LANG", "LC_ALL", "DBUS_SESSION_BUS_ADDRESS") if k in os.environ}
    env.update(HOME=str(sandbox / "home"), XDG_CACHE_HOME=str(sandbox / "cache"),
               XDG_CONFIG_HOME=str(sandbox / "config"), XDG_RUNTIME_DIR=str(sandbox / "runtime"),
               XDG_DATA_HOME=str(sandbox / "data"), XDG_SESSION_TYPE="wayland",
               GSETTINGS_BACKEND="memory", BOOK_TRANSLATOR_ROOT=str(sandbox / "data"))
    assert "DISPLAY" not in env and "WAYLAND_DISPLAY" not in env
    compositor = app = None
    server_log = sandbox / "weston.log"
    app_log = sandbox / "desktop.log"
    try:
        version = subprocess.check_output(["weston", "--version"], env=env, text=True, timeout=10).strip()
        print("ABT-WAYLAND-COMPOSITOR", version)
        compositor = subprocess.Popen(
            ["weston", "--backend=headless", "--renderer=pixman", "--no-config",
             "--socket=abt-private", "--width=1600", "--height=1000", "--idle-time=0",
             "--log=" + str(server_log)],
            env=env, cwd=sandbox, start_new_session=True,
            stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT,
        )
        socket = sandbox / "runtime" / "abt-private"
        deadline = time.monotonic() + 30
        while not socket.is_socket():
            assert compositor.poll() is None, "private Weston exited"
            assert time.monotonic() < deadline, "private Wayland socket not ready"
            time.sleep(0.2)
        client_env = dict(env, WAYLAND_DISPLAY="abt-private")
        registry = subprocess.check_output(["wayland-info"], env=client_env, text=True, timeout=20)
        for protocol in ("wl_compositor", "wl_subcompositor", "wl_output", "xdg_wm_base"):
            assert protocol in registry, protocol
        print("ABT-WAYLAND-PRIVATE-REGISTRY-PASS")
        client_env["WAYLAND_DEBUG"] = "client"
        with app_log.open("wb") as capture:
            app = subprocess.Popen([str(binary)], cwd=sandbox / "data", env=client_env,
                                   start_new_session=True, stdout=capture, stderr=subprocess.STDOUT)
            deadline = time.monotonic() + 45
            while True:
                assert app.poll() is None, "actual desktop exited before a rendered frame"
                assert compositor.poll() is None, "private Weston exited"
                assert app_log.stat().st_size <= 8 * 1024 * 1024, "trace resource cap"
                trace = app_log.read_text(encoding="utf-8", errors="replace")
                assert not re.search(r"wl_display" + SEP + r"\d+\.error\(", trace), "Wayland protocol error"
                result = evidence(trace)
                if result is not None:
                    time.sleep(1)
                    assert app.poll() is None and compositor.poll() is None
                    print("ABT-WAYLAND-ACTUAL-DESKTOP-FRAME-PASS", json.dumps(result, sort_keys=True))
                    break
                assert time.monotonic() < deadline, "no configured main-buffer and CSD-child commit"
                time.sleep(0.2)
    except Exception:
        # All logs originate from a synthetic empty library on a private bus.
        # Bounded tail only, and no environment or credential dump.
        for path in (server_log, app_log):
            if path.is_file():
                with path.open("rb") as f:
                    f.seek(max(0, path.stat().st_size - 16384))
                    print("ABT-WAYLAND-DIAGNOSTIC", path.name, f.read(16384).decode("utf-8", "replace"))
        raise
    finally:
        stop(app)
        stop(compositor)
assert hashlib.sha256(lock.read_bytes()).hexdigest() == "b6f270566568e866aa86747dc1be260cdcec2755a5497e7748fee29dedeb548b"
print("ABT-WAYLAND-FIXTURE-CLEANUP-PASS")
