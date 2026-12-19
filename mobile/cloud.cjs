const path = require('node:path')
process.chdir(path.resolve(__dirname, '..'))
const errors = []
const { PGlite } = require('@electric-sql/pglite'),
  fs = require('fs'),
  { chromium } = require('playwright'),
  { execFileSync } = require('child_process'),
  assert = require('assert')
const run = (s) => execFileSync('python3', ['-c', s], { encoding: 'utf8' }).trim()
;(async () => {
  const db = new PGlite()
  const [digest, payload, issue, token] = JSON.parse(
    run(`
from afk_sh import cloud,engine,mobile_pair
import hashlib,json,secrets
class Mock:
 secret=secrets.token_hex(32)
 url='https://test.supabase.co'
 key='dummy'
 def request(self,name,data):self.data=data
m=Mock()
token=mobile_pair.issue(m)
g=engine.new()
g["stamp"]+=120  # Freeze farming during the two-client revision test.
g.update(xp=10000,gold=12345,record=100,owned=list(range(10)),team=[0,1,2],coins=12,dust=100)
print(json.dumps([hashlib.sha256(m.secret.encode()).hexdigest(),cloud.pack(g,[],'t'),m.data,token]))
`),
  )
  await db.exec(
    'create role anon;create role authenticated;' +
      fs.readFileSync('afk_sh/cloud.sql', 'utf8').replace('VERIFIER', digest) +
      fs.readFileSync('afk_sh/pair.sql', 'utf8'),
  )
  const rpc = async (name, data) =>
    (
      await db.query(
        'select public.' +
          name +
          '(' +
          Object.keys(data)
            .map((k, i) => k + '=> $' + (i + 1))
            .join(',') +
          ') as result',
        Object.values(data),
      )
    ).rows[0].result
  await rpc('afk_sync', { pairing: issue.pairing, known: 0, candidate: payload })
  await rpc('afk_issue', issue)
  const b = await chromium.launch({ channel: 'chrome' })
  try {
    const p = await b.newPage({ viewport: { width: 375, height: 800 } })
    p.setDefaultTimeout(6000)
    p.on('pageerror', (e) => errors.push(e.stack || e.message))
    p.on('console', (m) => console.log(m.text().slice(-350)))
    await p.context().route('https://test.supabase.co/**', async (r) => {
      const req = r.request(),
        name = req.url().split('/').pop()
      const result = await rpc(name, req.postDataJSON())
      if(result?.revision) console.log(name, result.revision)
      await r.fulfill({ json: result, headers: { 'access-control-allow-origin': '*' } })
    })
    await p.goto((process.env.AFK_WEB_URL || 'http://127.0.0.1:8759/') + '#pair=' + token)
    const click = async (s) => {
      await p
        .locator('[data-do="' + s + '"]:visible')
        .last()
        .click()
      await p.waitForTimeout(250)
    }
    await click('pair')
    await click('ok')
    await p.waitForFunction(() => document.querySelector('#cloud').textContent === 'Đã đồng bộ')
    assert.equal(await rpc('afk_redeem', { ticket: JSON.parse(atob(token))[2] }), null)
    await click('tab heroes')
    await click('up')
    let res = await rpc('afk_sync', { pairing: issue.pairing, known: -1, candidate: null })
    assert.equal(res.revision, 2)
    console.log(
      run(
        "from afk_sh import cloud;g,h,o=cloud.unpack('" +
          res.payload +
          "');assert g['level'][0]==2 and len(h)==1;print('terminal reads upgrade')",
      ),
    )
    for (const name of [
      'pets',
      'wheel',
      'shop',
      'wardrobe',
      'stars',
      'quest',
      'tasks',
      'ascend',
      'runebag',
      'orders',
      'sets',
      'album',
      'feats',
      'badges',
      'report',
      'codex',
      'tower',
      'daily',
      'dungeon',
      'trip',
      'vault',
      'ruins',
      'world',
      'mirror',
      'rush',
    ]) {
      await click(
        'tab ' +
          ([
            'tower',
            'daily',
            'dungeon',
            'trip',
            'vault',
            'ruins',
            'world',
            'mirror',
            'rush',
          ].includes(name)
            ? 'activities'
            : 'menu'),
      )
      await click('go ' + name)
      await p.locator('article').waitFor({state:'visible'})
      if (['pets', 'wardrobe'].includes(name)) await click('skill 1')
      if (['daily', 'dungeon', 'tower'].includes(name)) {
        await click('act 0')
        if (await p.locator('[data-do=skip]').count()) await click('skip')
      }
      if (await p.locator('dialog').isVisible())
        throw Error(name + (await p.locator('dialog').innerText()))
    }
    await click('tab heroes')
    await p.context().route('https://test.supabase.co/**', offline)
    async function offline(r) {
      await r.abort()
    }
    await click('up')
    await p.waitForFunction(() => document.querySelector('#cloud').textContent === 'Mất kết nối')
    await p.context().unroute('https://test.supabase.co/**', offline)
    await p.reload()
    await p.waitForFunction(() => document.querySelector('#cloud').textContent === 'Đã đồng bộ')
    assert.match(await p.locator('#home').innerText(), /Lv[.]3/)
    const head = await rpc('afk_sync', { pairing: issue.pairing, known: -1, candidate: null })
    assert(
      (await rpc('afk_sync', { pairing: issue.pairing, known: head.revision, candidate: payload }))
        .ok,
    )
    await click('tab heroes')
    await click('up')
    await p.waitForFunction(() => document.querySelector('#cloud').textContent === 'Xung đột')
    await click('go cloud')
    await click('remote')
    await click('ok')
    await p.waitForFunction(() => document.querySelector('#cloud').textContent === 'Đã đồng bộ')
    assert.match(await p.locator('#home').innerText(), /Lv[.]1/)
    console.log('Conflict resolved')
    assert.deepEqual(errors, [])
  } finally {
    await b.close()
    await db.close()
  }
})()
