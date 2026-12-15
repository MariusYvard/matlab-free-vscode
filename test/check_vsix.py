"""Check the packaged assets and publisher before upload. No network or credentials."""
import hashlib
import json
from pathlib import Path
import sys
import zipfile
import xml.etree.ElementTree as ET

extension = Path(__file__).resolve().parents[1] / 'extension'
manifest = json.loads((extension / 'package.json').read_text(encoding='utf-8'))
version = manifest['version']
if len(sys.argv) > 1 and version != sys.argv[1]:
    sys.exit(f'Requested release differs from package version {version}')
target = sys.argv[2] if len(sys.argv)>2 else ''
assert target in ('', 'win32-x64', 'linux-x64')
suffix = f'-{target}' if target else ''
package = extension / f'matlab-free-vscode{suffix}-{version}.vsix'
with zipfile.ZipFile(package) as archive:
    metadata = json.loads(archive.read('extension/package.json'))
    identity = ET.fromstring(archive.read('extension.vsixmanifest')).find('.//{*}Identity')
    if identity.get('TargetPlatform', '') != target:
        sys.exit('Target platform mismatch')
    binaries = [p for p in archive.namelist() if 'mfv-worker' in p or p.endswith('.exe')]
    exe = 'extension/out/mfv-worker' + ('.exe' if target == 'win32-x64' else '')
    if binaries != ([exe] if target else []):
        sys.exit(f'Unexpected runtime binaries: {binaries}')
    if target:
        if not archive.read(exe).startswith(b'MZ' if target == 'win32-x64' else b'\x7fELF'):
            sys.exit('Unexpected executable format')
        if target == 'linux-x64' and not (archive.getinfo(exe).external_attr >> 16 & 0o111):
            sys.exit('Missing execute permission')
    for key, xml_key, expected in [('publisher', 'Publisher', 'MariusYvard'),
                                    ('name', 'Id', 'matlab-free-vscode'),
                                    ('version', 'Version', version)]:
        if manifest[key] != expected or metadata[key] != expected or identity.get(xml_key) != expected:
            sys.exit(f'Unexpected package identity: {key}')
    for path in ('out/extension.js', 'out/viewer.js', 'out/worker.js', 'out/THIRD_PARTY.txt',
                 'readme.md', 'changelog.md', 'LICENSE.txt', 'syntaxes/matlab.tmLanguage.json'):
        if not archive.read('extension/' + path).strip():
            sys.exit(f'Empty file: {path}')
    if not archive.read('extension/out/mfv_core.wasm').startswith(b'\x00asm'):
        sys.exit('Missing WebAssembly module')
    if metadata.get('author') != 'Marius Yvard':
        sys.exit('Unexpected author')
    for path in archive.namelist():
        if path.startswith(('extension/runtime/', 'extension/legacy/')) or path.endswith('.m'):
            sys.exit(f'Unexpected compatibility module: {path}')
        if path.endswith(('.js', '.json', '.md', '.vsixmanifest')):
            data = archive.read(path).lower()
            native_worker = target and path == 'extension/out/worker.js'
            if (b'child_process' in data and not native_worker) or any(
                    key in data for key in (b'octave', b'vscode-languageclient')):
                sys.exit(f'External interpreter reference in {path}')
    if any(path.endswith(('.vsix', '.map', '.env')) or '/node_modules/' in path for path in archive.namelist()):
        sys.exit('Unexpected development files')
print(f'{package.name} SHA256 {hashlib.sha256(package.read_bytes()).hexdigest()}')
