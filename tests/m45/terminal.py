"""Run against the built CLI with a real PTY, never a pipe."""
import os
from pathlib import Path
import queue
import re
import shutil
import socket
import subprocess
import tempfile
import threading
import time

CLI = [shutil.which("node"), str(Path("packages/texel/dist/cli.js").resolve())]
ANSI = re.compile(r"\x1b\[[0-9;?]*[a-zA-Z]")


def exercise(root, locale, interrupt=False):
    args = CLI + ["tui", "--project", str(root), "--locale", locale]
    env = dict(os.environ, NO_COLOR="1", TERM="xterm-256color")
    chunks = queue.Queue()
    if os.name == "nt":
        from winpty import PtyProcess
        proc = PtyProcess.spawn(args, env=env)
        read, send, resize = proc.read, proc.write, proc.setwinsize
        alive = proc.isalive
    else:
        import pty
        import termios
        master, slave = pty.openpty()
        initial = termios.tcgetattr(slave)
        def resize(rows, cols):
            termios.tcsetwinsize(slave, (rows, cols))
        resize(24, 80)
        proc = subprocess.Popen(args, stdin=slave, stderr=slave, stdout=slave, env=env)
        def read():
            return os.read(master, 4096).decode(errors="replace")
        def send(value):
            os.write(master, value.encode())
        def alive():
            return proc.poll() is None

    def pump():
        try:
            while data := read():
                chunks.put(data)
        except (OSError, EOFError):
            pass

    threading.Thread(target=pump, daemon=True).start()
    def expect(pattern):
        output = ""
        end = time.monotonic() + 20
        while time.monotonic() < end:
            try:
                output += chunks.get(timeout=0.2)
            except queue.Empty:
                continue
            if re.search(pattern, ANSI.sub("", output)):
                return
        raise AssertionError((pattern, ANSI.sub("", output)[-300:].replace(str(root), ".")))

    def key(value):
        send(value)
        time.sleep(0.12)

    try:
        expect("Texel  /")
        if interrupt:
            key("3")
            send("\r")
            expect("Compile documents")
            send("\x03")
            expect(r"Ctrl\+C")
        elif locale == "en":
            resize(26, 110)
            if os.name != "nt":
                import signal
                proc.send_signal(signal.SIGWINCH)
            expect("Write")
            key("/")
            key("tree")
            key("\r")
            expect("Book  notes")
            key("\r")
            expect("Chapter slug")
            key("/q")
            key("\r")
            expect("Cancelled")
            for slug in ["first", "second"]:
                key("9")
                key("\r")
                expect("Blog slug")
                key(slug)
                key("\r")
                expect("Title")
                key("\r")
                expect("Write files")
                key("y")
                key("\r")
                expect("Saved")
                assert (root / "blogs" / slug / "index.md").is_file()
            for _ in range(2):
                key("3")
                key("\r")
                expect("Content assets")
            key("4")
            key("\r")
            expect("Stop server")
            with socket.create_connection(("127.0.0.1", 4173), timeout=2):
                pass
            key("\r")
            expect("Texel  /")
            with socket.socket() as sock:
                assert sock.connect_ex(("127.0.0.1", 4173)) != 0
            manifest = root / "books/notes/index.md"
            manifest.write_text("---\nchapters: [missing.md]\n---\n", encoding="utf8")
            key("1")
            key("\r")
            expect(r"Errors [1-9]")
            key("3")
            key("\r")
            expect("No entries")
            key("q")
            expect("Texel  /")
            key("3")
            key("\r")
            expect("Build failed")
            key("q")
        else:
            key("k")
            key("\r")
            expect("缺失" if locale == "zh-CN" else "欠落")
            key("\x03")
        end = time.monotonic() + 6
        while alive() and time.monotonic() < end:
            time.sleep(0.1)
        assert not alive(), "TUI did not exit"
        status = proc.wait()
        assert status == (0 if locale == "en" and not interrupt else 130), status
        if os.name != "nt":
            assert termios.tcgetattr(slave) == initial
        print(locale, "interrupt" if interrupt else "session", "OK")
    finally:
        if os.name == "nt":
            proc.close(force=True)
        else:
            if alive():
                proc.kill()
                proc.wait()
            os.close(slave)
            os.close(master)


with tempfile.TemporaryDirectory() as tmp:
    project = Path(tmp) / "sample"
    subprocess.run(CLI + ["init", str(project), "--locale", "en"], check=True, capture_output=True)
    manifest = project / "books/notes/index.md"
    original = manifest.read_bytes()
    for language in ("en", "zh-CN", "ja"):
        exercise(project, language)

    # Make the compile phase long enough to interrupt from the terminal.
    manifest.write_bytes(original)
    with (project / "books/notes/ch01-intro.md").open("a", encoding="utf8") as chapter:
        chapter.write("\n\nA *paragraph* with **markup**.\n" * 15000)
    marker = project / "dist/keep.txt"
    marker.write_text("previous build")
    exercise(project, "en", interrupt=True)
    assert marker.read_text() == "previous build"
    assert not list(project.glob(".dist.texel-ssg-*"))
