"""Static corpus only. No checkout, extraction, import or execution of remote code."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import hashlib
import io
import json
import re
import subprocess
import sys
import tarfile
import time
import urllib.request

root = Path(sys.argv[1])
root.mkdir(parents=True,exist_ok=True)
digest = lambda data: hashlib.sha256(data).hexdigest()


def inspect(item):
    repo, ref = item['repo'], item['ref']
    assert re.fullmatch(r'[\w.-]+/[\w.-]+',repo)
    assert re.fullmatch(r'[\w./-]+',ref)
    assert item['license'] in ('MIT','BSD-3-Clause','BSD-2-Clause','Apache-2.0')
    path = root / (repo.replace('/','@')+'.json')
    if path.exists():
        cached=json.loads(path.read_bytes())
        if len(ref)!=40 or (cached['ref']==ref and cached['licenseHash']==item.get('licenseHash')):
            return cached
    url=f'https://codeload.github.com/{repo}/tar.gz/{ref}'
    try:
        with urllib.request.urlopen(url,timeout=25) as fp:
            blob=fp.read(5000001)
        if len(blob)>5000000:
            raise ValueError('archive limit')
        files=[]
        license_file=None
        with tarfile.open(fileobj=io.BytesIO(blob),mode='r:gz') as archive:
            rev=archive.pax_headers.get('comment','')
            assert re.fullmatch('[0-9a-f]{40}',rev)
            if len(ref)==40:
                assert rev==ref
            total=0
            for i,member in enumerate(archive):
                total+=member.size
                if i>6000 or total>32000000:
                    raise ValueError('expanded limit')
                if not member.isfile() or member.size>500000:continue
                name=member.name.partition('/')[2]
                if re.fullmatch(r'(?i)(license|licence|copying)([.-][^/]*)?',name):
                    license_file=digest(archive.extractfile(member).read())
                if not name.lower().endswith('.m'):continue
                data=archive.extractfile(member).read()
                if not data or b'\x00' in data:continue
                text=data.decode('utf-8-sig',errors='replace')
                if re.search(r'(?m)^\s*(#import|@interface|@implementation)',text):continue
                clean=re.sub(r'(?m)%[^\n]*','',text)
                kind='function' if clean.lstrip().startswith('function') else 'class' if clean.lstrip().startswith('classdef') else 'script'
                calls=set(re.findall(r'\b([a-zA-Z]\w{0,62})[ \t]*\(',clean,re.ASCII))
                local=set(re.findall(r'(?m)^\s*(\w+)\s*=',clean))
                files.append([digest(data),kind,sorted(calls-local)])
        if not files or not license_file:raise ValueError('missing source or license')
        if 'licenseHash' in item and item['licenseHash']!=license_file:
            raise ValueError('license changed')
        out=dict(repo=repo,ref=rev,license=item['license'],licenseHash=license_file,files=files)
        path.write_text(json.dumps(out))
        return out
    except Exception as e:
        print(repo,type(e).__name__,str(e)[:110],flush=True)


def discover():
    # Keep search results cached. Pin the exact Git revision in the final index.
    for size,limit in [('150..1200',10),('10..149',5)]:
        for page in range(1,limit+1):
            cache=root/f'page-{size}-{page}'
            if not cache.exists():
                query=f'language%3Amatlab+license%3Amit+fork%3Afalse+size%3A{size}+stars%3A%3E0'
                raw=subprocess.check_output(['gh','api',f'search/repositories?q={query}&sort=stars&per_page=100&page={page}'])
                cache.write_bytes(raw)
            for x in json.loads(cache.read_bytes())['items']:
                if (x.get('license') or {}).get('spdx_id')=='MIT':
                    yield dict(repo=x['full_name'],ref=x['default_branch'],license='MIT')


if __name__=='__main__':
    items=json.loads(Path(sys.argv[2]).read_bytes()) if len(sys.argv)>2 else discover()
    seen=set()
    output=[]
    with ThreadPoolExecutor(max_workers=4) as pool:
        batch=[]
        for item in items:
            if item['repo'] in seen:continue
            seen.add(item['repo'])
            batch.append(item)
            if len(batch)<25:continue
            output.extend(filter(None,pool.map(inspect,batch)))
            batch=[]
            print('Projects',len(output),'files',sum(len(p['files']) for p in output),flush=True)
            if not output:raise SystemExit('Network or license check failed')
            if len(output)>=1000:break
        output.extend(filter(None,pool.map(inspect,batch)))
    index=[{k:v for k,v in x.items() if k!='files'} for x in output[:1000]]
    (root/'index.json').write_text(json.dumps(index,indent=2))
