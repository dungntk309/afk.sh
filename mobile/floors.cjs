// A fresh browser profile with a local, high-level party. Never contact a cloud.
const { chromium } = require('playwright')
const { execFileSync } = require('node:child_process')
const assert = require('node:assert/strict')
const url = new URL(process.env.AFK_WEB_URL || 'http://127.0.0.1:8759/')
assert.equal(url.hostname, '127.0.0.1')
process.chdir(require('node:path').resolve(__dirname, '..'))
const save = execFileSync('python3', ['-c', `
import json
from afk_sh import engine as e, daily
g = e.new()
g.update(record=30, owned=[0,1,2,3], team=[0,1,2], omni=8, level=[10**6] * len(e.HERO), dungeon_best=[1, 0])
for k, _, n, _ in daily.WEEKLY: daily.record_task(g, k, n)
print(json.dumps(g))
`], {encoding: 'utf8'})

;(async () => {
  const browser = await chromium.launch({ channel: 'chrome' })
  try {
    const p = await browser.newPage({ viewport: { width: 390, height: 844 }, hasTouch: true })
    const errors = []
    p.on('pageerror', e => errors.push(e.stack))
    await p.goto(new URL('manifest.webmanifest', url).href)
    await p.evaluate(save => new Promise((resolve, reject) => {
      const req = indexedDB.open('afk-sh-mobile', 1)
      req.onupgradeneeded = () => req.result.createObjectStore('party')
      req.onerror = () => reject(req.error)
      req.onsuccess = () => {
        const tx = req.result.transaction('party', 'readwrite')
        tx.objectStore('party').put({save, seq: 1}, 'active')
        tx.oncomplete = () => { req.result.close(); resolve() }
        tx.onabort = () => reject(tx.error)
      }
    }), save)
    p.on('console', msg => { if (msg.type() === 'error') console.error(msg.text().slice(-500)) })
    await p.goto(url.href)
    const boot = async () => {
      try {
        await p.waitForSelector('#boot', {state:'hidden', timeout:25000})
      } catch (err) {
        console.error(await p.locator('#boot').innerText(), errors)
        throw err
      }
    }
    await boot()
    p.setDefaultTimeout(6000)
    const click = cmd => p.locator('[data-do="' + cmd + '"]:visible').first().click()
    await click('go tasks')
    await p.locator('article').getByText(/140\/140/).waitFor()
    await click('act 8')
    await p.locator('[data-do="act 8"]').filter({hasText:'Đã nhận'}).waitFor()
    await click('tab menu')
    await p.locator('article [data-do="go weekly"]').click()
    await p.locator('article').getByText(/Hạ 2.000 quái/).waitFor()
    await click('tab menu')
    await click('go ascend')
    await p.locator('[data-do=omni]').filter({hasText:'11'}).waitFor()
    await click('omni')
    await p.locator('[data-do=omni]').filter({hasText:'TẮT'}).waitFor()
    await click('tab activities')
    await click('go trip')
    for (let i = 0; i < 3; i++) {
      await click('shift 1')
      await p.locator('article').getByText(new RegExp(['Iris', 'Sora', 'Elin'][i])).first().waitFor()
    }
    await click('act 2')
    await p.locator('article').getByText(/Elin.*Vực sâu/).waitFor()
    await p.waitForFunction(() => document.querySelector('#trail')?.dataset.step != null)
    await p.reload()
    await boot()
    await click('tab menu')
    await click('go stars')
    await p.locator('[data-do=omni]').filter({hasText:'TẮT'}).waitFor()
    console.log('Daily bonus, week, saved toggle and expedition OK')
    const open = async () => {
      await click('tab activities')
      await click('go dungeon')
    }
    await open()
    await click('climb')
    await p.locator('#stage').filter({hasText:'Tầng 3'}).waitFor()
    await click('stopClimb')
    await p.locator('[data-do=nextFloor]').filter({hasText:'4'}).waitFor()
    await click('nextFloor')
    await p.locator('[data-do=nextFloor]').filter({hasText:'5'}).waitFor()
    await p.reload()
    await boot()
    await open()
    await p.locator('article').getByText(/Đã qua 4\/10/).waitFor()
    assert.deepEqual(errors, [])
    console.log('Dungeon auto, stop, next and reload OK')
  } finally {
    await browser.close()
  }
})()
