# Măsoară o reluare după cursa dintre surse, fără aplicație: pornește exemplul
# `race` al motorului cu un cache gol, apoi citește de la adresa locală ce citește
# mpv la reluarea unui MKV, pe rând: începutul (antetul), coada (lista de salturi)
# și bucata de la locul de reluare. Scrie după câte secunde a ales cursa și după
# câte a sosit tot ce trebuie pentru primul cadru (vezi docs/STREAMING.md).
#
#   cargo build -p noctura-torrent --example race
#   python3 scripts/measure_resume.py <folder gol> <parte, de ex. 0.5> <new|old> [--first-file] [--limit-mib 3] <link 1> <link 2> …
#
# `new`: cursa cere din timp bucata de reluare la fiecare candidat (`--resume`).
# `old`: o cere abia după cursă, ca înainte (`--warm-after`).
# Opțiunile de după `new|old` trec la exemplu: `--first-file` (primul fișier din
# torrent, de exemplu o imagine ISO liberă, în locul unui film) și `--limit-mib 3`
# (o legătură lentă: pe una rapidă cursa se termină în prima secundă).
# Fiecare rulare are nevoie de alt folder, altfel filmul e deja în cache.

import subprocess
import sys
import time
import urllib.request

RACE = "target/debug/examples/race"
HEAD = 64 * 1024
TAIL = 2 * 1024 * 1024
AT_RESUME = 4 * 1024 * 1024


def main():
    folder, share, variant, links = sys.argv[1], float(sys.argv[2]), sys.argv[3], sys.argv[4:]
    flag = {"new": "--resume", "old": "--warm-after"}[variant]
    started = time.time()
    race = subprocess.Popen([RACE, folder, flag, str(share)] + links,
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    try:
        for line in race.stdout:
            if line.startswith("URL "):
                _, url, size = line.split()
                break
        else:
            print("cursa n-a dat nicio adresă")
            return
        chosen = time.time() - started
        size = int(size)
        read(url, 0, HEAD)
        head = time.time() - started
        read(url, size - TAIL, TAIL)
        tail = time.time() - started
        read(url, int(size * share), AT_RESUME)
        ready = time.time() - started
        print(f"{variant} cursa {chosen:.2f} s, început {head:.2f} s, coadă {tail:.2f} s, "
              f"reluarea gata {ready:.2f} s")
    finally:
        race.stdin.close()
        race.kill()


def read(url, start, length):
    """Citește `length` octeți de la `start`, cum citește mpv: o cerere cu Range."""
    request = urllib.request.Request(url, headers={"Range": f"bytes={start}-"})
    with urllib.request.urlopen(request, timeout=120) as answer:
        left = length
        while left > 0:
            chunk = answer.read(min(left, 64 * 1024))
            if not chunk:
                break
            left -= len(chunk)


main()
