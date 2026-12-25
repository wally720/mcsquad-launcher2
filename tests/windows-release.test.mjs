import { strict as assert } from 'node:assert'
import { execFileSync } from 'node:child_process'
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { releaseConfig, releaseManifest, releaseVersion } from '../scripts/windows-release.mjs'

const cargo = (version) => `[package]\nname = "test"\nversion = "${version}"\nedition = "2024"\n\n[dependencies]\n`
assert.equal(releaseVersion(cargo('1.2.3-rc.1'), 'v1.2.3-rc.1'), '1.2.3-rc.1')
for (const [version, tag] of [['0.0.0', 'v0.0.0'], ['1.2.3', 'v1.2.4'], ['1.2.3-01', 'v1.2.3-01'], ['1.2.3+build', 'v1.2.3+build']]) {
  assert.throws(() => releaseVersion(cargo(version), tag))
}
assert.throws(() => releaseConfig(''))
const config = releaseConfig('production public key')
assert.equal(config.bundle.createUpdaterArtifacts, true)
assert.match(config.plugins.updater.endpoints[0], /^https:\/\/github\.com\/wally720\/mcsquad-launcher2\/releases\/latest\//)
assert.match(config.plugins.mcsquadUpdates.prereleaseEndpoint, /^https:\/\/github\.com\/wally720\/mcsquad-launcher2\/releases\/download\/preview\//)
const manifest = releaseManifest('1.2.3-rc.1', 'MCSquad_1.2.3-rc.1_x64-setup.exe', 'signature\n')
assert.equal(manifest.platforms['windows-x86_64'].signature, 'signature')
assert.match(manifest.platforms['windows-x86_64'].url, /\/v1\.2\.3-rc\.1\/MCSquad_1\.2\.3-rc\.1_x64-setup\.exe$/)
assert.throws(() => releaseManifest('1.2.3', 'bad.msi', 'signature'))
assert.throws(() => releaseManifest('1.2.3', 'MCSquad Launcher_1.2.3_x64-setup.exe', 'signature'))
assert.throws(() => releaseManifest('1.2.3', 'good_1.2.3_x64-setup.exe', ''))
assert.throws(() => releaseManifest('1.2.3', 'good_1.2.2_x64-setup.exe', 'signature'))
const workflow = readFileSync('.github/workflows/windows-release.yml', 'utf8')
assert.match(workflow, /environment: production-release/)
assert.match(workflow, /github\.ref_protected/)
assert.match(workflow, /git merge-base --is-ancestor HEAD refs\/remotes\/origin\/main/)
assert.match(workflow, /node scripts\/windows-notices\.mjs --check/)
assert.match(workflow, /--draft.*--verify-tag/)
assert.doesNotMatch(workflow, /--clobber/)
const temp = mkdtempSync(join(tmpdir(), 'mcsquad-release-test-'))
try {
  mkdirSync(join(temp, 'src-tauri'))
  writeFileSync(join(temp, 'src-tauri', 'Cargo.toml'), cargo('1.2.3'))
  const script = resolve('scripts/windows-release.mjs')
  const env = { SystemRoot: process.env.SystemRoot }
  const run = () => execFileSync(process.execPath, [script, 'config', 'v1.2.3', join(temp, 'config.json')], { cwd: temp, env, stdio: 'pipe' })
  assert.throws(run)
  env.TAURI_SIGNING_PRIVATE_KEY = 'synthetic-private-key'
  env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD = 'synthetic-password'
  assert.throws(run)
  env.PRODUCTION_UPDATER_PUBLIC_KEY = 'synthetic-public-key'
  run()
  assert.equal(JSON.parse(readFileSync(join(temp, 'config.json'), 'utf8')).plugins.updater.pubkey, 'synthetic-public-key')
} finally {
  rmSync(temp, { recursive: true, force: true })
}
console.log('Windows release contract tests passed.')
