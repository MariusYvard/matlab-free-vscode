"""Refresh the standalone report from reviewed benchmark data, without a network connection."""
from base64 import b64encode
from gzip import compress
import json
from pathlib import Path
import sys


def render(data, output):
    raw = data.read_bytes()
    doc = json.loads(raw)
    if not doc['rows'] or doc['versions'] != ['0.55.0', '0.56.0']:
        raise ValueError('Expected paired MATLAB Free 0.56.0 data')
    template = Path(__file__).with_name('report056.template.html').read_text(encoding='utf-8')
    if template.count('__GZ__') != 1:
        raise ValueError('Expected one data slot in the template')
    payload = b64encode(compress(raw, mtime=0)).decode('ascii')
    output.write_text(template.replace('__GZ__', payload), encoding='utf-8')


if __name__ == '__main__':
    docs = Path(__file__).resolve().parents[2] / 'docs'
    target = Path(sys.argv[1]) if len(sys.argv) > 1 else docs / 'performances-056.html'
    render(docs / 'benchmark-056.json', target)
