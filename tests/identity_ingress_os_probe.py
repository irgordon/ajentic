#!/usr/bin/env python3
"""Root-only probe in an explicitly disposable Linux VM. Never run on a host with AJENTIC installed."""
import argparse
import array
import os
import pathlib
import pwd
import grp
import shutil
import socket
import subprocess
import time

CONFIG = pathlib.Path("/etc/ajentic")
RUNTIME = pathlib.Path("/run/ajentic")
SOCKET = RUNTIME / "authority.sock"
SERVICE, OPERATOR, OBSERVER, ADMIN, WORKER, GROUP = range(61001, 61007)
REQUEST = b"authenticate-v1"


def switch(uid):
    os.setgroups([GROUP])
    os.setgid(GROUP)
    os.setuid(uid)


def ask(reader, uid, message=REQUEST):
    pid = os.fork()
    if pid == 0:
        try:
            switch(uid)
            if reader is None:
                client = socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET)
                client.settimeout(4)
                client.connect(str(SOCKET))
            else:
                client = reader
            client.sendall(message)
            reply = client.recv(128)
            os.write(1, reply + b"\n")
            if uid == WORKER:
                assert reply == b"identity.unknown_credential", reply
            elif message != REQUEST:
                assert reply == b"identity.invalid_ingress_request", reply
            else:
                role = {OPERATOR: b"operator", OBSERVER: b"observer", ADMIN: b"identity_admin"}[uid]
                assert reply == b"identity.authenticated:" + role, reply
        except BaseException as error:
            os.write(2, (str(error) + "\n").encode())
            os._exit(1)
        os._exit(0)
    _, status = os.waitpid(pid, 0)
    assert os.waitstatus_to_exitcode(status) == 0


def delegated_socket():
    """Operator connects, then transfers its connected descriptor to a worker."""
    receive, send = socket.socketpair(socket.AF_UNIX, socket.SOCK_SEQPACKET)
    pid = os.fork()
    if pid == 0:
        try:
            receive.close()
            switch(OPERATOR)
            with socket.socket(socket.AF_UNIX, socket.SOCK_SEQPACKET) as client:
                client.connect(str(SOCKET))
                descriptors = array.array("i", [client.fileno()])
                send.sendmsg([b"fd"], [(socket.SOL_SOCKET, socket.SCM_RIGHTS, descriptors)])
        except BaseException as error:
            os.write(2, (str(error) + "\n").encode())
            os._exit(1)
        os._exit(0)
    send.close()
    receive.settimeout(4)
    descriptors = array.array("i")
    with receive:
        data, control, flags, _ = receive.recvmsg(2, socket.CMSG_SPACE(descriptors.itemsize), socket.MSG_CMSG_CLOEXEC)
    for level, kind, contents in control:
        if level == socket.SOL_SOCKET and kind == socket.SCM_RIGHTS:
            descriptors.frombytes(contents[:len(contents) - len(contents) % descriptors.itemsize])
    _, status = os.waitpid(pid, 0)
    try:
        assert os.waitstatus_to_exitcode(status) == 0
        assert data == b"fd" and not flags & socket.MSG_CTRUNC and len(descriptors) == 1
        with socket.socket(fileno=descriptors.pop()) as transferred:
            transferred.settimeout(4)
            ask(transferred, WORKER)
    finally:
        for descriptor in descriptors:
            os.close(descriptor)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=pathlib.Path)
    parser.add_argument("--disposable-vm", action="store_true", required=True)
    args = parser.parse_args()
    if os.geteuid() != 0 or os.uname().sysname != "Linux" or os.uname().machine != "x86_64":
        raise SystemExit("requires root in a disposable Linux x86-64 VM")
    if CONFIG.exists() or CONFIG.is_symlink() or RUNTIME.exists() or RUNTIME.is_symlink():
        raise SystemExit("refusing to touch pre-existing AJENTIC paths")
    for uid in (SERVICE, OPERATOR, OBSERVER, ADMIN, WORKER):
        try:
            pwd.getpwuid(uid)
        except KeyError:
            pass
        else:
            raise RuntimeError(f"test UID {uid} already allocated")
    try:
        grp.getgrgid(GROUP)
    except KeyError:
        pass
    else:
        raise RuntimeError("test GID already allocated")
    binary = args.binary.resolve(strict=True)
    if not binary.is_file():
        raise SystemExit("binary must be a regular file")
    created = []
    service = None
    try:
        CONFIG.mkdir(mode=0o755)
        created.append(CONFIG)
        CONFIG.chmod(0o755)
        RUNTIME.mkdir(mode=0o750)
        created.append(RUNTIME)
        os.chown(RUNTIME, SERVICE, GROUP)
        RUNTIME.chmod(0o2750)
        with (CONFIG / "principals.conf").open("x", encoding="ascii") as file:
            file.write(f"{OPERATOR} op operator\n{OBSERVER} ob observer\n{ADMIN} admin identity_admin\n")
        (CONFIG / "principals.conf").chmod(0o644)
        service = subprocess.Popen([str(binary), "identity-service"], preexec_fn=lambda: switch(SERVICE))
        for _ in range(100):
            if SOCKET.is_socket():
                break
            assert service.poll() is None, "service exited"
            time.sleep(0.05)
        else:
            raise RuntimeError("socket did not become ready")
        for uid in (OPERATOR, OBSERVER, ADMIN, WORKER):
            ask(None, uid)
        ask(None, OPERATOR, b"authenticate-v1:observer")
        delegated_socket()
        ask(None, OPERATOR)
        print("UID separation, role rejection, delegated FD rejection and valid request after rejection passed")
    finally:
        if service is not None:
            service.terminate()
            service.wait(timeout=5)
        for directory in reversed(created):
            shutil.rmtree(directory)


if __name__ == "__main__":
    main()
