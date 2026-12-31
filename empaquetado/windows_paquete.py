"""Collect reco-gui.exe with every DLL it needs. Usage: windows_paquete.py <reco-gui.exe> <conda env> <runtime cache> <output>"""

import json
from pathlib import Path
import shutil
import sys
import zipfile

import pefile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from stage_windows_desktop import MANIFEST, runtime_archive  # noqa: E402

exe, env, cache, output = map(Path, sys.argv[1:5])
output.mkdir()
available = {}
for folder in (env / "Library/bin", env):
    for path in folder.glob("*.dll"):
        if path.name.lower().startswith("api-ms-win-"):
            continue  # part of Windows 10 and later
        available.setdefault(path.name.lower(), path)

pending = [exe, env / "Library/bin/ffmpeg.exe", env / "Library/bin/ffprobe.exe"]
# Loaded by name at run time, so no import table mentions them.
pending += [available[name] for name in ("vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll") if name in available]
seen, outside = set(), set()
while pending:
    path = pending.pop()
    if path.name.lower() in seen:
        continue
    seen.add(path.name.lower())
    shutil.copy2(path, output / path.name)
    image = pefile.PE(str(path), fast_load=True)
    image.parse_data_directories([
        pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_IMPORT"],
        pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_DELAY_IMPORT"]])
    entries = getattr(image, "DIRECTORY_ENTRY_IMPORT", []) + getattr(image, "DIRECTORY_ENTRY_DELAY_IMPORT", [])
    for entry in entries:
        name = entry.dll.decode().lower()
        if name in available:
            pending.append(available[name])
        elif not name.startswith(("api-ms-win-", "ext-ms-")):
            outside.add(name)
print(len(seen), "archivos; de Windows:", " ".join(sorted(outside)))

for name, component in json.loads(MANIFEST.read_text()).items():
    with zipfile.ZipFile(runtime_archive(cache, name, component, False)) as archive:
        for member in component["libraries"] + component["notices"]:
            target = (output / Path(member).name if member in component["libraries"]
                      else output / "notices" / name / Path(member).name)
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(archive.read(member))
for record in (env / "conda-meta").glob("*.json"):
    data = json.loads(record.read_text(encoding="utf-8"))
    with (output / "notices" / "bibliotecas.txt").open("a", encoding="utf-8") as stream:
        stream.write(f"{data['name']} {data['version']}  {data.get('license', '')}  {data.get('url', '')}\n")
root = Path(__file__).resolve().parents[1]
for name in ("LICENSE", "THIRD_PARTY_NOTICES.md", "empaquetado/LEEME.txt"):
    shutil.copy2(root / name, output)
