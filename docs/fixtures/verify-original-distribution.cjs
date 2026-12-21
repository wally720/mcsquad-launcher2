const assert = require('node:assert/strict')
const fs = require('node:fs/promises')
const http = require('node:http')
const path = require('node:path')
const { once } = require('node:events')
const { createRequire } = require('node:module')
const { test } = require('node:test')

const reference = process.env.MCSQUAD_REFERENCE
const scratch = process.env.MCSQUAD_QA_SCRATCH
assert(reference && scratch, 'Set MCSQUAD_REFERENCE and MCSQUAD_QA_SCRATCH.')
const fromReference = createRequire(path.resolve(reference, 'package.json'))
assert.equal(require(path.resolve(reference, 'node_modules/helios-core/package.json')).version, '2.3.0')
const { DistributionAPI } = fromReference('helios-core/common')
const fixture = require('./distribution-v1.0.116.sanitized.json')

test('MCSquad v1.1.12 distribution contract', async t => {
    const workspace = await fs.mkdtemp(path.join(path.resolve(scratch), 'f0-distro-'))
    const cachePath = path.join(workspace, 'distribution.json')
    const common = path.join(workspace, 'common')
    const instances = path.join(workspace, 'instances')
    let response = { status: 200, body: JSON.stringify(fixture) }
    let requests = 0
    const server = http.createServer((_request, reply) => {
        requests++
        reply.writeHead(response.status, { 'Content-Type': 'application/json' })
        reply.end(response.body)
    })
    t.after(async () => {
        try {
            await new Promise((resolve, reject) => {
                server.close(error => error ? reject(error) : resolve())
            })
        } finally {
            await fs.rm(workspace, { recursive: true, force: true })
        }
    })
    server.listen(0, '127.0.0.1')
    await once(server, 'listening')
    const url = `http://127.0.0.1:${server.address().port}/distribution.json`
    const reader = (dev = false) => new DistributionAPI(workspace, common, instances, url, dev)

    const api = reader()
    await t.test('downloads the catalog and writes the cache', async () => {
        const fetched = await api.getDistribution()
        assert.deepEqual(fetched.rawDistribution, fixture)
        assert.deepEqual(JSON.parse(await fs.readFile(cachePath, 'utf8')), fixture)
    })

    await t.test('resolves Java options, module flags and artifact roots', async () => {
        const distribution = await api.getDistribution()
        const main = distribution.getMainServer()
        assert.equal(main.rawServer.minecraftVersion, '1.21.1')
        assert.equal(main.port, 25568)
        assert.equal(main.effectiveJavaOptions.suggestedMajor, 21)
        assert.equal(main.effectiveJavaOptions.supported, '>=21 <22')

        function flatten(modules) {
            return modules.flatMap(module => [module, ...flatten(module.subModules)])
        }
        const modules = flatten(main.modules)
        const roots = {
            File: path.join(instances, main.rawServer.id),
            ForgeHosted: path.join(common, 'libraries'),
            ForgeMod: path.join(common, 'modstore'),
            Library: path.join(common, 'libraries'),
            VersionManifest: path.join(common, 'versions'),
        }
        assert.equal(main.modules.length, 118)
        assert.equal(modules.length, 170)
        assert.equal(modules.filter(module => module.rawModule.classpath === false).length, 5)
        const optional = modules.filter(module => !module.getRequired().value)
        assert.equal(optional.length, 4)
        assert(optional.every(module => module.getRequired().def === true))
        const withoutMd5 = modules.filter(module => !Object.hasOwn(module.rawModule.artifact, 'MD5'))
        assert.deepEqual(withoutMd5.map(module => module.rawModule.type), ['File'])

        for (const module of modules) {
            const { type, artifact, id } = module.rawModule
            const relative = path.relative(roots[type], module.getPath())
            assert(relative && !path.isAbsolute(relative) && !relative.split(path.sep).includes('..'))
            if (type === 'File') assert.equal(relative, path.normalize(artifact.path))
            if (type === 'VersionManifest') assert.equal(relative, path.join(id, `${id}.json`))
        }
    })

    await t.test('falls back to cache on HTTP 404', async () => {
        response = { status: 404, body: '{}' }
        assert.deepEqual((await reader().getDistribution()).rawDistribution, fixture)
    })

    await t.test('preserves the cache when remote JSON is malformed', async () => {
        response = { status: 200, body: '{' }
        assert.deepEqual((await reader().getDistribution()).rawDistribution, fixture)
        assert.deepEqual(JSON.parse(await fs.readFile(cachePath, 'utf8')), fixture)
    })

    await t.test('keeps the in-memory distribution on refresh if disk cache is corrupt', async () => {
        const previouslyLoaded = await api.getDistribution()
        await fs.writeFile(cachePath, '{')
        assert.equal(await api.refreshDistributionOrFallback(), previouslyLoaded)
    })

    await t.test('rejects startup when both remote and disk cache are malformed', async () => {
        await assert.rejects(reader().getDistribution(), /Unable to load distribution/)
    })

    await t.test('loads the separate development catalog without HTTP', async () => {
        const previousRequests = requests
        const developmentFixture = { ...fixture, version: 'fixture-dev' }
        await fs.writeFile(path.join(workspace, 'distribution_dev.json'), JSON.stringify(developmentFixture))
        assert.deepEqual((await reader(true).getDistribution()).rawDistribution, developmentFixture)
        assert.equal(requests, previousRequests)
    })
})
