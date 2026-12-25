import { readFileSync, writeFileSync } from 'node:fs'
import { basename, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const repository = 'wally720/mcsquad-launcher2'
const base = `https://github.com/${repository}/releases`
const semver = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*))*))?$/

export function releaseVersion(cargo, tag) {
  const section = cargo.match(/^\[package\][^\S\r\n]*\r?\n([\s\S]*?)(?=^\[|(?![\s\S]))/m)?.[1]
  const version = section?.match(/^version\s*=\s*"([^"]+)"\s*$/m)?.[1]
  if (!version || !semver.test(version) || version === '0.0.0' || tag !== `v${version}`) {
    throw new Error('The protected tag must match the non-placeholder Cargo package version.')
  }
  return version
}

export function releaseConfig(pubkey) {
  if (!pubkey?.trim()) throw new Error('The production updater public key is required.')
  return {
    bundle: { active: true, createUpdaterArtifacts: true, windows: { nsis: { installMode: 'currentUser' } } },
    plugins: {
      updater: { pubkey: pubkey.trim(), endpoints: [`${base}/latest/download/latest.json`] },
      mcsquadUpdates: { prereleaseEndpoint: `${base}/download/preview/latest.json` },
    },
  }
}

export function releaseManifest(version, installer, signature) {
  if (!semver.test(version) || version === '0.0.0') throw new Error('Invalid release version.')
  const name = basename(installer)
  if (!/^[A-Za-z0-9][A-Za-z0-9._-]+$/.test(name) || !name.endsWith(`_${version}_x64-setup.exe`) || !signature?.trim()) {
    throw new Error('A Windows x64 NSIS installer and its nonempty signature are required.')
  }
  return {
    version,
    platforms: {
      'windows-x86_64': {
        signature: signature.trim(),
        url: `${base}/download/${encodeURIComponent(`v${version}`)}/${encodeURIComponent(name)}`,
      },
    },
  }
}

function main() {
  const [action, tag, target] = process.argv.slice(2)
  const version = releaseVersion(readFileSync('src-tauri/Cargo.toml', 'utf8'), tag)
  if (action === 'config') {
    if (!process.env.TAURI_SIGNING_PRIVATE_KEY?.trim() || !process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD?.trim()) {
      throw new Error('Production signing key and password are required.')
    }
    writeFileSync(target, JSON.stringify(releaseConfig(process.env.PRODUCTION_UPDATER_PUBLIC_KEY), null, 2))
  } else if (action === 'manifest') {
    const installer = process.argv[5]
    const sig = readFileSync(`${installer}.sig`, 'utf8')
    writeFileSync(join(target, 'latest.json'), JSON.stringify(releaseManifest(version, installer, sig), null, 2))
  } else {
    throw new Error('Expected config or manifest.')
  }
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) main()
