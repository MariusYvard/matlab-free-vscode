const { execFileSync } = require('node:child_process')
const fs = require('node:fs')
const path = require('node:path')
const root = path.join(__dirname, '..')
const target = 'wasm32-unknown-unknown'
execFileSync('cargo', ['rustc', '--locked', '--release', '--lib', '--target', target, '--', '-C', 'target-feature=+simd128'], {
    cwd: path.join(root, 'core'), stdio: 'inherit'
})
fs.mkdirSync('out', { recursive: true })
const targetDir = path.resolve(root, 'core', process.env.CARGO_TARGET_DIR || 'target')
fs.copyFileSync(path.join(targetDir, target, 'release', 'mfv_core.wasm'), 'out/mfv_core.wasm')
fs.copyFileSync(path.join(root, 'LICENSE'), 'LICENSE')

const targets = [target]
for (const name of ['mfv-worker', 'mfv-worker.exe']) fs.rmSync(path.join('out',name),{force:true})
if (process.env.MFV_BUILD_NATIVE) {
    const host = execFileSync('rustc', ['-vV'], {encoding:'utf8'}).match(/^host: (\S+)/m)[1]
    const platform = process.platform + '-' + process.arch
    const hosts = {
        'win32-x64': ['x86_64-pc-windows-msvc','x86_64-pc-windows-gnu'],
        'linux-x64': ['x86_64-unknown-linux-gnu'],
        'linux-arm64': ['aarch64-unknown-linux-gnu'],
        'darwin-x64': ['x86_64-apple-darwin'],
        'darwin-arm64': ['aarch64-apple-darwin']
    }
    const cross = process.env.MFV_CROSS_APPLE === '1'
    if (cross && (platform !== 'darwin-x64' || process.env.MFV_BUILD_NATIVE !== 'darwin-arm64'))
        throw Error('Only Intel Mac to Apple Silicon cross builds are supported')
    if ((!cross && platform !== process.env.MFV_BUILD_NATIVE) || !hosts[platform]?.includes(host))
        throw Error('Rust host mismatch: ' + host + ' / ' + platform)
    const triple = cross ? 'aarch64-apple-darwin' : host
    targets.push(triple)
    execFileSync('cargo', ['build','--locked','--release','--target',triple,'--bin','mfv-worker'], {
        cwd: path.join(root,'core'), stdio:'inherit'
    })
    const exe = process.platform === 'win32' ? 'mfv-worker.exe' : 'mfv-worker'
    fs.copyFileSync(path.join(targetDir,triple,'release',exe), path.join('out',exe))
    if (process.platform !== 'win32') fs.chmodSync(path.join('out',exe),0o755)
}

// Include notices for the union of linked platforms.
const seen = new Set()
const notices = []
for (const target of targets) {
    const metadata = JSON.parse(execFileSync('cargo', [
        'metadata', '--locked', '--format-version', '1', '--filter-platform', target
    ], {cwd: path.join(root,'core'), encoding:'utf8', maxBuffer:8*1024*1024}))
    for (const pkg of metadata.packages.filter(p => p.source)) {
        if (seen.has(pkg.id)) continue
        seen.add(pkg.id)
        const dir = path.dirname(pkg.manifest_path)
        const licenses = fs.readdirSync(dir).filter(name => /^LICENSE/.test(name))
        notices.push(pkg.name + ' ' + pkg.version + ' · ' + pkg.license)
        for (const name of licenses) notices.push(fs.readFileSync(path.join(dir,name),'utf8'))
    }
}
fs.writeFileSync('out/THIRD_PARTY.txt', notices.join('\n\n'))
