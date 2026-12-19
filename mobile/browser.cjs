const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const path = require('node:path')
process.chdir(path.resolve(__dirname, '..'))
const errors = []
const { chromium, webkit } = require('playwright')
;(async () => {
  const b = await (process.argv[2] === 'webkit'
    ? webkit.launch()
    : chromium.launch({ channel: 'chrome' }))
  try {
    const p = await b.newPage({
      viewport: { width: 390, height: 844 },
      isMobile: true,
      hasTouch: true,
    })
    p.setDefaultTimeout(5000)
    p.on('pageerror', (m) => errors.push(m.message))
    p.on('console', (m) => console.log(m.text().slice(-350)))
    p.on('requestfailed', (r) => console.log('failed', r.url()))
    await p.goto(process.env.AFK_WEB_URL || 'http://127.0.0.1:8759/')
    await p.waitForSelector('#boot', { state: 'hidden', timeout: 15000 })
    const shot = async (n) => {
      await p.waitForTimeout(400)
      await p.screenshot({
        path: 'output/playwright/' + (process.argv[2] || 'chrome') + '-' + n + '.png',
      })
    }
    const click = async (s) => {
      // Commands such as open and equip are ignored during a worker refresh.
      await p.waitForFunction(() => !busy)
      await p
        .locator('[data-do="' + s + '"]:visible')
        .first()
        .click()
      await p.waitForTimeout(180)
    }
    await shot('home')
    assert(
      await p.evaluate(
        () =>
          document.querySelector('#battle').getContext('2d').getImageData(400, 400, 1, 1)
            .data[3] === 255,
      ),
    )
    const skins = JSON.parse(
      execFileSync(
        'python3',
        [
          '-c',
          `
from afk_sh import engine, events
from mobile.src.bridge import palette
import json
g=engine.new()
def test(s):
    h=engine.HERO.index(s['hero'])
    g['skin'][h]=s['id']
    return h,palette(g,h)
print(json.dumps(list(map(test, events.SKINS))))
`,
        ],
        { encoding: 'utf8' },
      ),
    )
    await p.evaluate((list) => {
      const canvas = document.createElement('canvas')
      canvas.width = 192
      canvas.height = 144
      const c = canvas.getContext('2d', { willReadFrequently: true })
      for (const [h, colors] of list) {
        function sample(dye) {
          pixelCast.dress(h, dye)
          c.clearRect(0, 0, 192, 144)
          c.drawImage(Chibi.hero(h, 0, 0, pixelCast.dye(h)), 0, 0, 192, 144)
          return canvas.toDataURL()
        }
        const base = sample(null)
        if (base === sample(colors) || base !== sample(null)) throw Error('Skin ' + h)
      }
    }, skins)
    console.log('Verified skins', skins.length)
    await click('tab bag')
    await click('open 10')
    // The worker commits the resulting bag before the loot dialog appears.
    await p.locator('[data-do="item 0"]').first().waitFor()
    if (await p.locator('dialog').isVisible()) {
      assert.equal(await p.locator('dialog h2').innerText(), 'Kết quả')
      await click('ok')
      await p.locator('dialog').waitFor({state:'hidden'})
    }
    await shot('bag')
    await click('item 0')
    await click('equip')
    await click('best')
    await click('tab heroes')
    await shot('hero')
    // Reproduce a tap during a background update without relying on timer alignment.
    await p.waitForFunction(() => !busy)
    await p.evaluate(() => {
      send()
      document.querySelector('[data-do="up"]').click()
    })
    await p.getByText('Lv.2', { exact: true }).first().waitFor()
    await click('go skill')
    await click('skill 0')
    await shot('skill')
    await click('tab activities')
    await click('go training')
    await click('trial')
    await shot('trial')
    await p.evaluate(() => navigator.serviceWorker.ready.then(() => true))
    await p.context().setOffline(true)
    await p.reload()
    await p.waitForSelector('#boot', { state: 'hidden', timeout: 10000 })
    assert.match(await p.locator('#home').innerText(), /Lv[.]2/)
    assert.match(await p.locator('.reward').innerText(), /0 trong kho/)
    await p.setViewportSize({ width: 320, height: 640 })
    assert(await p.evaluate(() => document.body.scrollWidth <= innerWidth))
    await shot('small')
    console.log('Touch controls and offline reload OK')
    assert.deepEqual(errors, [])
  } finally {
    await b.close()
  }
})()
