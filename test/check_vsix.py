"""Check the packaged assets and publisher before upload. No network or credentials."""
import hashlib
import json
import re
from pathlib import Path
import sys
import subprocess
import tempfile
import zipfile
import xml.etree.ElementTree as ET

extension = Path(__file__).resolve().parents[1] / 'extension'
manifest = json.loads((extension / 'package.json').read_text(encoding='utf-8'))
version = manifest['version']
if len(sys.argv) > 1 and version != sys.argv[1]:
    sys.exit(f'Requested release differs from package version {version}')
target = sys.argv[2] if len(sys.argv)>2 else ''
assert target in ('', 'win32-x64', 'linux-x64', 'linux-arm64', 'darwin-x64', 'darwin-arm64')
suffix = f'-{target}' if target else ''
package = extension / f'matlab-free-vscode{suffix}-{version}.vsix'
with zipfile.ZipFile(package) as archive:
    metadata = json.loads(archive.read('extension/package.json'))
    vsix = ET.fromstring(archive.read('extension.vsixmanifest'))
    identity = vsix.find('.//{*}Identity')
    english = json.loads(archive.read('extension/package.nls.json'))
    french = json.loads(archive.read('extension/package.nls.fr.json'))
    keys = set(re.findall(r'"%([\w.]+)%"', json.dumps(metadata)))
    if not keys or keys != english.keys() or keys != french.keys():
        sys.exit('Incomplete en/fr manifest translations')
    if any(not label.strip() for messages in (english, french) for label in messages.values()):
        sys.exit('Empty manifest translation')
    if metadata.get('description') != '%description%' or (
            vsix.findtext('.//{*}Metadata/{*}Description') != english['description']):
        sys.exit('Expected localized VS Code description and plain English gallery description')
    keywords = metadata['keywords']
    tags = vsix.findtext('.//{*}Metadata/{*}Tags').split(',')
    if len(keywords) > 30 or len(set(keywords)) != len(keywords) or not set(keywords) <= set(tags):
        sys.exit('Invalid or missing Marketplace keywords')
    guide = archive.read('extension/readme.md').decode('utf-8')
    for language, anchor in (('English', 'english'), ('Guide FR', 'guide-fr')):
        if f'## {language}' not in guide.splitlines() or f'](#{anchor})' not in guide:
            sys.exit(f'Missing guide or navigation for {language}')
    if manifest.get('icon') != 'icon.png' or metadata.get('icon') != 'icon.png':
        sys.exit('Missing extension icon declaration')
    if vsix.findtext('.//{*}Metadata/{*}Icon') != 'extension/icon.png' or (
            archive.read('extension/icon.png') != (extension / 'icon.png').read_bytes()):
        sys.exit('VSIX icon differs from the extension icon')
    if identity.get('TargetPlatform', '') != target:
        sys.exit('Target platform mismatch')
    binaries = [p for p in archive.namelist() if 'mfv-worker' in p or p.endswith('.exe')]
    exe = 'extension/out/mfv-worker' + ('.exe' if target == 'win32-x64' else '')
    if binaries != ([exe] if target else []):
        sys.exit(f'Unexpected runtime binaries: {binaries}')
    if target:
        image = archive.read(exe)
        arm = target.endswith('-arm64')
        if target == 'win32-x64':
            pe = int.from_bytes(image[60:64], 'little')
            valid = image.startswith(b'MZ') and image[pe:pe+6] == b'PE\x00\x00\x64\x86'
        elif target.startswith('linux-'):
            valid = image.startswith(b'\x7fELF\x02\x01') and int.from_bytes(image[18:20], 'little') == (183 if arm else 62)
        else:
            valid = image.startswith(b'\xcf\xfa\xed\xfe') and int.from_bytes(image[4:8], 'little') == (0x100000c if arm else 0x1000007)
        if not valid:
            sys.exit('Unexpected executable format or architecture for ' + target)
        if target != 'win32-x64' and not (archive.getinfo(exe).external_attr >> 16 & 0o100):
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
    languages = {entry['id']: entry for entry in metadata['contributes']['languages']}
    for language, suffix in [('matlab', '.m'), ('simscape', '.ssc')]:
        assert suffix in languages[language]['extensions']
        json.loads(archive.read('extension/' + languages[language]['configuration'].removeprefix('./')))
        grammar, = [g for g in metadata['contributes']['grammars'] if g['language'] == language]
        assert json.loads(archive.read('extension/' + grammar['path'].removeprefix('./')))['scopeName'] == grammar['scopeName']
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
    if target and '--smoke' in sys.argv[3:]:
        with tempfile.TemporaryDirectory() as tmp:
            for name in ('extension/out/worker.js', 'extension/out/mfv_core.wasm', exe):
                asset = Path(archive.extract(name, tmp))
                if name == exe and target != 'win32-x64':
                    asset.chmod(archive.getinfo(name).external_attr >> 16 & 0o777)
            worker = str(Path(tmp) / 'extension/out/worker.js')
            subprocess.run(['node', str(extension / 'test/package-smoke.cjs'), worker], check=True)
            subprocess.run(['node', 'test/relay.cjs', worker], cwd=extension.parent, check=True)
            if '--thermal-ring' in sys.argv[3:]:
                subprocess.run([sys.executable, 'test/thermal-ring.py', worker],
                               cwd=extension.parent, check=True)
print(f'{package.name} SHA256 {hashlib.sha256(package.read_bytes()).hexdigest()}')
