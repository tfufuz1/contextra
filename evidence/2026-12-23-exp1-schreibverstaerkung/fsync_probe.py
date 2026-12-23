"""Gerätebytes je fdatasync in vorab genullter Datei: ausgerichtet gegen angehängt."""
import os, sys, time
N, L = 20000, 3098
stat = "/sys/class/block/%s/stat" % sys.argv[2]
def written():
    f = open(stat).read().split()
    return int(f[6]) * 512, int(f[4])
def run(name, offset_of, size):
    path = os.path.join(sys.argv[1], "probe.bin")
    fd = os.open(path, os.O_CREAT | os.O_RDWR | os.O_TRUNC, 0o600)
    total = offset_of(N) + 8192
    for p in range(0, total, 4096):
        os.pwrite(fd, bytes(4096), p)
    os.fsync(fd); os.sync(); time.sleep(8)
    buf = os.urandom(size)
    b0, w0 = written(); lat = []
    for i in range(N):
        os.pwrite(fd, buf, offset_of(i))
        t = time.perf_counter(); os.fdatasync(fd); lat.append(time.perf_counter() - t)
    os.sync(); time.sleep(8)
    b1, w1 = written(); lat.sort()
    print(f"{name}: je_commit_B={(b1-b0)/N:.0f} ios={(w1-w0)/N:.2f} p50_us={lat[N//2]*1e6:.0f} p99_us={lat[N*99//100]*1e6:.0f}")
    os.close(fd); os.unlink(path)
run("angehaengt_3098", lambda i: i * L, L)
run("ausgerichtet_3098", lambda i: i * 4096, L)
