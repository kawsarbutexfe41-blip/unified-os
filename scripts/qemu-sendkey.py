#!/usr/bin/env python3
"""Type text into a QEMU guest via the HMP monitor UNIX socket (sendkey).

Used by the automated installer/performance tests to sign in through the real
GTK greeter. Only plain US-layout characters are supported.

usage: qemu-sendkey.py <monitor.sock> [--delay-ms N] [--wait-sock SECS] --text TEXT
       qemu-sendkey.py <monitor.sock> --keys "ret shift-t e s t"
"""
import argparse
import socket
import sys
import time

SPECIAL = {
    "-": "minus", ".": "dot", "_": "shift-minus", " ": "spc",
    "\n": "ret", "\r": "ret", "\t": "tab", "/": "slash", ":": "shift-semicolon",
    ";": "semicolon", "=": "equal", ",": "comma", "@": "shift-2",
}


def char_to_key(ch):
    if ch.isalpha() and ch.isascii():
        return ch.lower() if ch.islower() else "shift-" + ch.lower()
    if ch.isdigit():
        return ch
    return SPECIAL.get(ch)


def connect_with_retry(path, wait_s):
    deadline = time.time() + wait_s
    last = None
    while time.time() < deadline:
        try:
            s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            s.settimeout(3.0)
            s.connect(path)
            return s
        except OSError as e:
            last = e
            time.sleep(0.5)
    raise SystemExit(f"could not connect to QEMU monitor socket {path}: {last}")


def drain(sock):
    try:
        sock.recv(8192)
    except Exception:
        pass


def send(sock, line, delay):
    sock.sendall((line + "\n").encode("ascii"))
    time.sleep(delay)
    drain(sock)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("sock")
    ap.add_argument("--text", default=None)
    ap.add_argument("--keys", default=None, help="space-separated raw QEMU key names")
    ap.add_argument("--delay-ms", type=int, default=140)
    ap.add_argument("--wait-sock", type=float, default=30.0)
    args = ap.parse_args()

    sock = connect_with_retry(args.sock, args.wait_sock)
    delay = max(0.02, args.delay_ms / 1000.0)
    drain(sock)
    if args.text is not None:
        keys = []
        skipped = []
        for ch in args.text:
            k = char_to_key(ch)
            if k:
                keys.append(k)
            else:
                skipped.append(ch)
        if skipped:
            print("unsupported characters skipped: " + repr("".join(skipped)), file=sys.stderr)
    elif args.keys is not None:
        keys = args.keys.split()
    else:
        raise SystemExit("nothing to send: pass --text or --keys")
    for k in keys:
        send(sock, "sendkey " + k, delay)
    sock.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
