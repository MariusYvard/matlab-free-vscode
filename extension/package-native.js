const {execFileSync} = require('node:child_process')
const target = process.platform + '-' + process.arch
if (!['linux-x64','linux-arm64','darwin-x64','darwin-arm64','win32-x64'].includes(target)) throw Error('Use npm run package for this platform')
const vsce = require.resolve('@vscode/vsce/vsce')
execFileSync(process.execPath, [vsce, 'package', '--target', target, '--no-dependencies'], {
    env: { ...process.env, MFV_BUILD_NATIVE: target }, stdio: 'inherit'
})
