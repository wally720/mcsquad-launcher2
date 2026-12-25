import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'

const read = path => readFileSync(path, 'utf8').replaceAll('\r\n', '\n')
const lock = createHash('sha256').update(read('src-tauri/Cargo.lock')).digest('hex')
const header = `MCSquad Launcher Arcade — Windows x64 native dependency notices\nCargo.lock SHA-256: ${lock}\n`
const target = 'src-tauri/third-party/windows/NOTICES.txt'
const reportPath = process.argv[2]

if (reportPath === '--check') {
  const notices = read(target)
  assert(notices.startsWith(header), 'Windows notices do not match Cargo.lock')
  assert.match(notices, /MPL-2\.0[\s\S]*option-ext@0\.2\.0/)
  assert.match(notices, /https:\/\/static\.crates\.io\/crates\/option-ext\/option-ext-0\.2\.0\.crate/)
} else {
  assert(reportPath, 'Pass the cargo-about JSON report or --check')
  const { crates, licenses } = JSON.parse(read(reportPath))
  const id = crate => `${crate.name}@${crate.version}`
  const packages = new Map(crates.filter(x => x.package.source).map(({ package: crate }) => [id(crate), crate]))
  assert.equal(packages.size, crates.length - 1, 'Expected only crates.io packages and the launcher')
  const source = crate => {
    assert.match(crate.source, /^registry\+https:\/\/github\.com\/rust-lang\/crates\.io-index$/)
    return `https://static.crates.io/crates/${crate.name}/${crate.name}-${crate.version}.crate`
  }
  const upstream = {
    'alloc-stdlib@0.3.0': 'alloc-stdlib-0.3.0.txt',
    'webview2-com@0.39.1': 'webview2-0.39.1.txt',
    'webview2-com-sys@0.39.1': 'webview2-0.39.1.txt',
    'webview2-com-macros@0.8.1': 'webview2-com-macros-0.8.1.txt',
  }
  const texts = new Map()
  const covered = new Set()
  function add(text, names) {
    const normalized = text.replaceAll('\r\n', '\n').replace(/[ \t]+$/gm, '').trim()
    if (!texts.has(normalized)) texts.set(normalized, new Set())
    for (const name of names) {
      texts.get(normalized).add(name)
      covered.add(name)
    }
  }

  for (const license of licenses) {
    const names = license.used_by.map(({ crate }) => id(crate)).filter(name => packages.has(name))
    if (license.source_path && names.length) {
      add(`[${license.id}]\n${license.text}`, names)
    } else {
      // Use the original notices instead of cargo-about's placeholder copyright templates.
      for (const name of names) {
        const folder = dirname(packages.get(name).manifest_path)
        const files = readdirSync(folder, { withFileTypes: true }).filter(file =>
          file.isFile() && /^(licen[sc]e|notice|copying|copyright|unlicense)([._ -]|$)/i.test(file.name),
        )
        assert(files.length || upstream[name], `Missing original notices for ${name}`)
        for (const file of files) add(read(join(folder, file.name)), [name])
        if (upstream[name]) add(read(join('scripts/windows-license-sources', upstream[name])), [name])
      }
    }
  }
  for (const name of packages.keys()) assert(covered.has(name), `No notice for ${name}`)
  const index = [...packages.keys()].sort().map(name => `${name} — ${source(packages.get(name))}`)
  const sections = [...texts].map(([body, names]) => `${[...names].sort().join(', ')}\n\n${body}`).sort()
  writeFileSync(target, `${header}
Source packages (including the source for MPL-2.0 components):
${index.join('\n')}

License texts and attributions:

${sections.join('\n\n----------------------------------------\n\n')}\n`)
}
