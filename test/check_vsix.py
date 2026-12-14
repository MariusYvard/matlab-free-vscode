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
package = extension / f'matlab-free-vscode-{version}.vsix'
with zipfile.ZipFile(package) as archive:
    metadata = json.loads(archive.read('extension/package.json'))
    identity = ET.fromstring(archive.read('extension.vsixmanifest')).find('.//{*}Identity')
    for key, xml_key, expected in [('publisher', 'Publisher', 'MariusYvard'),
                                    ('name', 'Id', 'matlab-free-vscode'),
                                    ('version', 'Version', version)]:
        if manifest[key] != expected or metadata[key] != expected or identity.get(xml_key) != expected:
            sys.exit(f'Unexpected package identity: {key}')
    for path in ('out/extension.js', 'out/worker.js', 'out/THIRD_PARTY.txt',
                 'readme.md', 'changelog.md', 'LICENSE.txt', 'syntaxes/matlab.tmLanguage.json'):
        if not archive.read('extension/' + path).strip():
            sys.exit(f'Empty file: {path}')
    if not archive.read('extension/out/mfv_core.wasm').startswith(b'\x00asm'):
        sys.exit('Missing WebAssembly module')
    if not any(path.startswith('extension/runtime/') and path.endswith('.m') for path in archive.namelist()):
        sys.exit('Missing Octave runtime')
    if any(path.endswith(('.vsix', '.map', '.env')) or '/node_modules/' in path for path in archive.namelist()):
        sys.exit('Unexpected development files')
print(f'{package.name} SHA256 {hashlib.sha256(package.read_bytes()).hexdigest()}')
