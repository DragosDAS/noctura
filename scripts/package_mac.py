#!/usr/bin/env python3
"""Face `dist/Noctura.app`, o aplicație de Mac care merge și pe un Mac fără Homebrew.

De ce: playerul folosește libmpv, pe care la dezvoltare îl ia Homebrew din
/opt/homebrew. Pe alt Mac biblioteca nu există, deci o copiem în aplicație
(`Contents/Frameworks`), împreună cu toate bibliotecile de care depinde ea
(ffmpeg, libass ș.a.). Apoi schimbăm căile din fiecare fișier ca să le caute
acolo (`@rpath/...`), nu în /opt/homebrew, și semnăm din nou totul, pentru că
macOS refuză pe Apple Silicon un fișier schimbat după semnare.

libmpv din Homebrew e compilat cu partea GPL, ca și Noctura (GPL-3.0-or-later),
deci licența aplicației merge cu ele. Textul licenței ajunge în `Resources`.

Folosire, din rădăcina proiectului:  python3 scripts/package_mac.py
"""

import os
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT / "dist" / "Noctura.app"
BINARY = ROOT / "target" / "release" / "noctura"
# Bibliotecile din aceste foldere nu există pe un Mac obișnuit, deci le copiem.
OUTSIDE = ("/opt/homebrew/", "/usr/local/")
# Unde caută Homebrew bibliotecile scrise ca `@rpath/nume.dylib`.
BREW_LIB = Path("/opt/homebrew/lib")

INFO_PLIST = """<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Noctura</string>
<key>CFBundleDisplayName</key><string>Noctura</string>
<key>CFBundleIdentifier</key><string>app.noctura</string>
<key>CFBundleExecutable</key><string>noctura</string>
<key>CFBundleIconFile</key><string>Noctura</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.30</string>
<key>CFBundleVersion</key><string>0.1.30</string>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
"""


def run(*args):
    subprocess.run(args, check=True)


def linked_libraries(file):
    """Căile bibliotecilor de care depinde `file`, așa cum sunt scrise în el."""
    out = subprocess.run(["otool", "-L", str(file)], capture_output=True, text=True, check=True)
    names = []
    # Primul rând e numele fișierului; restul sunt câte o bibliotecă pe rând.
    for line in out.stdout.splitlines()[1:]:
        names.append(line.strip().split(" (")[0])
    return names


def real_location(name):
    """Unde e pe disc o bibliotecă scrisă ca o cale sau ca `@rpath/...`."""
    if name.startswith("@rpath/") or name.startswith("@loader_path/"):
        return BREW_LIB / Path(name).name
    return Path(name)


def needs_copy(name):
    if name.startswith("@rpath/") or name.startswith("@loader_path/"):
        return (BREW_LIB / Path(name).name).exists()
    return name.startswith(OUTSIDE)


def make_skeleton():
    if APP.exists():
        shutil.rmtree(APP)
    for folder in ("MacOS", "Frameworks", "Resources"):
        (APP / "Contents" / folder).mkdir(parents=True)
    (APP / "Contents" / "Info.plist").write_text(INFO_PLIST)
    shutil.copy(BINARY, APP / "Contents" / "MacOS" / "noctura")
    shutil.copytree(ROOT / "crates" / "app" / "assets", APP / "Contents" / "Resources" / "assets")
    # Sursele de căutare și rândurile de pe Acasă; aplicația le caută aici (`web.rs`).
    shutil.copytree(ROOT / "indexers", APP / "Contents" / "Resources" / "indexers")
    shutil.copy(ROOT / "LICENSE", APP / "Contents" / "Resources" / "LICENSE")
    # Iconița din Dock și Finder; sursa ei e `scripts/icon/noctura.svg`.
    shutil.copy(ROOT / "scripts" / "icon" / "Noctura.icns", APP / "Contents" / "Resources" / "Noctura.icns")


def homebrew_rpaths(file):
    """Căile de căutare (LC_RPATH) din `file` care trimit în Homebrew."""
    out = subprocess.run(["otool", "-l", str(file)], capture_output=True, text=True, check=True)
    paths = []
    lines = out.stdout.splitlines()
    for index, line in enumerate(lines):
        if line.strip() == "cmd LC_RPATH":
            path = lines[index + 2].strip().split(" ")[1]
            if path.startswith(OUTSIDE):
                paths.append(path)
    return paths


def copy_library(name, frameworks):
    """Copiază biblioteca în `Frameworks` și îi dă numele `@rpath/...`."""
    target = frameworks / Path(name).name
    shutil.copy(os.path.realpath(real_location(name)), target)
    os.chmod(target, 0o644)
    run("install_name_tool", "-id", f"@rpath/{target.name}", str(target))
    # Altfel biblioteca ar putea găsi în continuare fișiere din Homebrew pe Mac-ul
    # nostru, iar greșeala s-ar vedea abia pe alt Mac.
    for path in homebrew_rpaths(target):
        run("install_name_tool", "-delete_rpath", path, str(target))
    return target


def bundle_libraries():
    """Pornește de la executabil și copiază, pe rând, tot ce lipsește pe alt Mac."""
    frameworks = APP / "Contents" / "Frameworks"
    executable = APP / "Contents" / "MacOS" / "noctura"
    run("install_name_tool", "-add_rpath", "@executable_path/../Frameworks", str(executable))
    to_fix = [executable]
    copied = set()
    while to_fix:
        file = to_fix.pop()
        for name in linked_libraries(file):
            if not needs_copy(name):
                continue
            base = Path(name).name
            if base not in copied:
                copied.add(base)
                to_fix.append(copy_library(name, frameworks))
            if name != f"@rpath/{base}":
                run("install_name_tool", "-change", name, f"@rpath/{base}", str(file))
    return len(copied)


def sign():
    """Semnătură locală („-”): ajunge ca aplicația să pornească pe Mac-ul tău.
    Pentru alte Mac-uri fără avertisment trebuie un cont Apple Developer."""
    for library in (APP / "Contents" / "Frameworks").iterdir():
        run("codesign", "--force", "--sign", "-", str(library))
    run("codesign", "--force", "--sign", "-", str(APP))


def main():
    run("cargo", "build", "--release", "-p", "noctura")
    make_skeleton()
    count = bundle_libraries()
    sign()
    print(f"Gata: {APP} ({count} biblioteci copiate în Frameworks)")


if __name__ == "__main__":
    main()
