const { chromium } = require('playwright')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const out = path.join(__dirname, '../output/playwright/worlds')
fs.mkdirSync(out, { recursive: true })
const save = (name, data) =>
  fs.writeFileSync(path.join(out, name + '.png'), Buffer.from(data.split(',')[1], 'base64'))
;(async () => {
  const browser = await chromium.launch({ channel: 'chrome' })
  try {
    const p = await browser.newPage({ viewport: { width: 390, height: 844 } })
    const errors = []
    p.on('pageerror', (e) => {
      errors.push(e.message)
      console.error(e.message)
    })
    await p.goto(process.env.AFK_WEB_URL || 'http://127.0.0.1:8759/')
    await p.waitForSelector('#boot', { state: 'hidden', timeout: 15000 })
    await p.waitForTimeout(600)
    const snap = () => p.evaluate(() => document.querySelector('#battle').toDataURL())
    save('live', await snap())
    await p.screenshot({ path: path.join(out, 'phone.png') })
    // Exercise every formation without editing a save or waiting for unlocks.
    const rows = await p.evaluate(() => {
      const result = []
      const initial = v.frames[0]
      const original = BattleWorld.draw
      let slots
      BattleWorld.draw = (...args) => {
        slots = args[6].slice(3)
        original(...args)
      }
      try {
        for (const mode of ['chibi', 'local', 'classic']) {
          creatures.value = mode
          for (const n of [1, 3, 4, 5, 6, 7, 8]) {
            const frame = [...initial]
            frame[2] = Array(n).fill(100)
            trial = {
              ...v,
              // The live casts target slots from a different formation.
              iris: [], bramEffects: [], bram_casts: {},
              zone: 0,
              monster: 0,
              boss: n === 1,
              frames: [frame],
              duration: 5,
              at: performance.now(),
            }
            drawOnce()
            const start = slots[0][0]
            trial.at -= 300
            drawOnce()
            const mid = slots[0][0]
            trial.at -= 1800
            drawOnce()
            if (n > 1 && !(start > mid && mid > slots[0][0])) throw Error('Entrance ' + n)
            const xs = slots.map(([x]) => x)
            const ys = slots.map(([, y]) => y)
            if (n === 1 && xs[0] !== 236) throw Error('Boss moved')
            if (
              xs.some((x, i) => x > 286 || x < 150 || (i > 0 && x - xs[i - 1] < 19)) ||
              Math.max(...ys) - Math.min(...ys) > 3
            )
              throw Error('Formation ' + n)
            if ([6, 8].includes(n))
              result.push([mode + n, document.querySelector('#battle').toDataURL()])
          }
        }
      } finally {
        BattleWorld.draw = original
        creatures.value = 'chibi'
        trial = null
        drawOnce()
      }
      return result
    })
    for (const [name, image] of rows) save(name, image)
    const fps = await p.evaluate(async () => {
      const draw = BattleWorld.draw
      let count = 0
      BattleWorld.draw = (...args) => {
        count++
        draw(...args)
      }
      const start = performance.now()
      await new Promise((resolve) => setTimeout(resolve, 2000))
      BattleWorld.draw = draw
      return (count * 1000) / (performance.now() - start)
    })
    console.log('Live combat FPS (2 s sample)', fps.toFixed(1))
    const samples = await p.evaluate(() => {
      // Skin geometry must change even with no palette, including skin id zero.
      for (let id = 0; id < 18; id++) {
        const h = id < 16 ? Math.floor(id / 2) : id - 8
        for (const pose of [0, 2]) {
          const base = Chibi.hero(h, pose, 0, null, null)
          if (base.toDataURL() === Chibi.hero(h, pose, 0, null, id).toDataURL())
            throw Error('Missing costume ' + id)
        }
      }
      const pets = new Set()
      for (let i = 0; i < 9; i++)
        for (const evolved of [false, true]) pets.add(Chibi.pet(i, evolved, 0).toDataURL())
      if (pets.size !== 18) throw Error('Duplicate companions')
      const images = BattleWorld.themes.map(({ name }, i) => {
        const a = BattleWorld.preview(i, 0).toDataURL(),
          b = BattleWorld.preview(i, 1).toDataURL()
        if (a === b || a !== BattleWorld.preview(i, 120).toDataURL())
          throw Error('Ambient loop ' + name)
        return [name, a]
      })
      const tile = document.createElement('canvas')
      tile.width = 960
      tile.height = 288
      const c = tile.getContext('2d')
      c.imageSmoothingEnabled = false
      c.fillStyle = '#526e72'
      c.fillRect(0, 0, 960, 288)
      for (let h = 0; h < 10; h++) {
        c.drawImage(Chibi.hero(h, 0, 0), h * 96, 0, 96, 96)
        c.drawImage(Chibi.beast(h, 0, -1, false), h * 96, 96, 96, 96)
        c.drawImage(Chibi.beast(h, 0, h, true), h * 96, 192, 96, 96)
      }
      for (let h = 10; h < 16; h++)
        for (let pose = 0; pose < 4; pose++) Chibi.beast(h, pose, -1, true)
      return [...images, ['cast', tile.toDataURL()]]
    })
    for (let [name, img] of samples) save(name, img)
    assert.equal(new Set(samples.map((a) => a[1])).size, 11)
    await p.evaluate(() => {
      window.observed = { actors: new Set(), monsters: 0, hits: 0, skills: 0 }
      // Inspect the actual Rust draw list, including damage response and order.
      const plan = Chibi.plan
      Chibi.plan = input => {
        const scene = plan(input)
        for (const [hero,,,hit] of scene.actors) {
          observed.actors.add(hero)
          if (hit < 125) observed.hits++
        }
        for (const [args] of scene.monsters) {
          observed.monsters++
          if (args[2] < 125) observed.hits++
        }
        return scene
      }
      const draw = BattleWorld.draw
      BattleWorld.draw = (...a) => {
        if (a[4].some((e) => e[6] && a[5] - e[0] < 0.25)) observed.skills++
        draw(...a)
      }
    })
    const viewport = await p.locator('#battle').boundingBox()
    for (let i = 0; i < 10; i++) {
      await p.selectOption('#environment', String(i))
      await p.selectOption('#creatures', ['classic', 'local', 'chibi'][i % 3])
      await p.waitForTimeout(760)
      assert.deepEqual(await p.locator('#battle').boundingBox(), viewport)
      save('battle-' + i, await snap())
    }
    await p.selectOption('#environment', '-1')
    await p.selectOption('#creatures', 'chibi')
    for (let cmd of ['tab activities', 'go training', 'trial'])
      await p
        .locator('[data-do="' + cmd + '"]:visible')
        .first()
        .click()
    await p.waitForSelector('[data-do="skip"]', { timeout: 5000 })
    await p.waitForTimeout(950)
    save('training', await snap())
    const result = await p.evaluate(() => ({ ...observed, actors: [...observed.actors] }))
    console.log(result)
    assert(result.actors.length && result.monsters && result.hits)
    await p.goto('file://' + path.resolve(__dirname, '../docs/battle-worlds/index.html'))
    await p.click('#toggle')
    await p.click('#next')
    assert.equal(await p.locator('select').inputValue(), '1')
    const download = p.waitForEvent('download')
    await p.click('a')
    assert.equal((await download).suggestedFilename(), 'Ancient Ruins.png')
    assert.deepEqual(errors, [])
  } finally {
    await browser.close()
  }
})()
