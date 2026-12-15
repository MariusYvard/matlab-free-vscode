const { execFileSync } = require('node:child_process')
const fs = require('node:fs')
const path = require('node:path')
const root = path.join(__dirname, '..')
const target = 'wasm32-unknown-unknown'
execFileSync('cargo', ['build', '--locked', '--release', '--lib', '--target', target], {
    cwd: path.join(root, 'core'), stdio: 'inherit'
})
fs.mkdirSync('out', { recursive: true })
const targetDir = path.resolve(root, 'core', process.env.CARGO_TARGET_DIR || 'target')
fs.copyFileSync(path.join(targetDir, target, 'release', 'mfv_core.wasm'), 'out/mfv_core.wasm')
fs.copyFileSync(path.join(root, 'LICENSE'), 'LICENSE')

// Include notices from the exact versions linked into the portable runtime.
const metadata = JSON.parse(execFileSync('cargo', [
    'metadata', '--locked', '--format-version', '1', '--filter-platform', target
], {cwd: path.join(root,'core'), encoding:'utf8', maxBuffer:8*1024*1024}))
const notices = []
for (const pkg of metadata.packages.filter(p => p.source)) {
    const dir = path.dirname(pkg.manifest_path)
    const licenses = fs.readdirSync(dir).filter(name => /^LICENSE/.test(name))
    notices.push(pkg.name + ' ' + pkg.version + ' · ' + pkg.license)
    for (const name of licenses) notices.push(fs.readFileSync(path.join(dir,name),'utf8'))
}
fs.writeFileSync('out/THIRD_PARTY.txt', notices.join('\n\n'))
