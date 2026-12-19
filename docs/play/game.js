const $ = (s) => document.querySelector(s),
  all = (s) => document.querySelectorAll(s)
const worker = new Worker('worker.js')
let link = location.hash.startsWith('#pair=') ? location.hash.slice(6) : ''
if (link) history.replaceState(null, '', location.pathname)
let climb, autoClimb = false, climbTimer, restoreScroll
let deferred,
  playback = [],
  summary = '',
  replaySpeed = 1
let page = link ? 'cloud' : 'home',
  hero = 0,
  idx = -1,
  start = 0,
  stack = [],
  v,
  state = {},
  busy = false,
  refreshing = false,
  refreshRevision,
  loaded = false,
  trial,
  clock = 0,
  last = 0,
  attack = -1000,
  noticeTimer,
  accept,
  low = localStorage.low === '1',
  offline = false
const num = (n) => n.toLocaleString('vi-VN', { notation: n > 999999 ? 'compact' : 'standard' })
function toast(text) {
  clearTimeout(noticeTimer)
  $('#notice').textContent = text
  $('#notice').hidden = false
  noticeTimer = setTimeout(() => ($('#notice').hidden = true), 3600)
}
function modal(label, text, fn) {
  const d = $('dialog')
  $('dialog h2').textContent = label
  $('dialog p').textContent = text
  $('[data-do=cancel]').hidden = !fn
  accept = fn
  d.showModal()
}
function send(cmd, j = 0, sub = 0) {
  if (busy) return
  busy = true
  refreshing = !cmd
  refreshRevision = state.revision
  worker.postMessage({
    revision: state.revision,
    page,
    hero,
    idx,
    start,
    cmd,
    j,
    sub,
    element: Number($('#element')?.value) || 0,
    link: cmd === 'pair' ? link : '',
  })
}
function stopClimb() {
  clearTimeout(climbTimer)
  autoClimb = false
  climb = null
}
function nextFloor() {
  if (!climb || trial || busy || document.hidden || $('dialog').open) {
    autoClimb = false
    return
  }
  const { page: target, j, sub } = climb
  climb = null
  page = target
  send('continue', j, sub)
}
function go(next, id = -1, remember = true) {
  stopClimb()
  if (remember && page !== next) stack.push({ page, idx, start, hero, scroll: $('article').scrollTop })
  if (!remember || next === 'home') stack = []
  page = next
  idx = id
  start = 0
  $('article').scrollTop = 0
  send()
}
function back() {
  const prev = stack.pop()
  if (!prev) return go('home')
  ;({ page, idx, start, hero } = prev)
  restoreScroll = prev.scroll
  $('article').scrollTop = 0
  send()
}
function shift(delta) {
  hero =
    v.heroes[(v.heroes.findIndex((h) => h.id === hero) + delta + v.heroes.length) % v.heroes.length]
      .id
  idx = -1
  send()
}
function panel() {
  const h = v.heroes.find((a) => a.id === hero) || v.heroes[0]
  const numbers = page === 'heroes' ? [...h.stats.slice(0,2), ...h.cost.slice(0,2)].map(num) : []
  const {frames, replays, ...view} = v
  const {linked, conflict, status, backup} = state
  return JSON.parse(renderMenu({
    v:view, page, hero, idx, start, low, offline, numbers, state:{linked, conflict, status, backup},
    active:stack[0]?.page || page, replay:!!trial, label:trial?.label, speed:replaySpeed,
    climb, autoClimb, wallet:[v.gold,v.xp,v.coins,v.kills].map(num),
  }))
}
function render() {
  if (!loaded) return
  Chibi.equip(v.heroes.map(h=>h.id),v.heroes)
  for (const h of v.heroes) pixelCast.dress(h.id, h.palette)
  $('#home').inert = page !== 'home'
  const screen = panel()
  $('nav').innerHTML = screen.nav
  $('#wallet').innerHTML = screen.wallet
  $('#zone').textContent = v.zone
  $('#stage').textContent = screen.stage
  $('#fight').innerHTML = screen.fight
  $('#home').innerHTML = screen.home
    all('.hero canvas').forEach((canvas) => {
      const h = Number(canvas.parentElement.dataset.do.split(' ')[1])
      const ctx = canvas.getContext('2d')
      ctx.imageSmoothingEnabled = false
      ctx.drawImage(Chibi.hero(h, 0, 0, pixelCast.dye(h)), -2, 0, 64, 64)
    })
  $('article').hidden = page === 'home'
  if (page !== 'home') {
    $('#title').textContent = screen.title
    const area = $('#pair')
    if (area && document.activeElement === area && !state.linked) return
    if (area && !state.linked) link = area.value
    const html = screen.html
    if ($('#content').dataset.last !== html) {
      $('#content').innerHTML = html
      $('#content').dataset.last = html
      if ($('#pair')) $('#pair').value = link
    }
    if (restoreScroll != null) {
      $('article').scrollTop = restoreScroll
      restoreScroll = null
    }
    if ($('#look') && v.preview) {
      const pen = $('#look').getContext('2d')
      pen.clearRect(0, 0, 92, 96)
      const { hero, skin, palette } = v.preview
      pen.imageSmoothingEnabled = false
      pen.drawImage(Chibi.hero(hero, 0, 0, palette?.map(pixelCast.ramp), skin), -2, 0, 96, 96)
    }
  }
}
document.addEventListener('click', (e) => {
  if (e.target.id === 'portrait') attack = performance.now() + 300
  const button = e.target.closest('button')
  if (!button) return
  if (busy) {
    // A periodic redraw can overlap a tap. Never queue a second purchase behind a command.
    if (refreshing ||
        /^(go |tab |back|ok|cancel|hero |shift |skill |item )/.test(button.dataset.do))
      deferred = button.dataset.do
    return
  }
  const [cmd, a, b] = button.dataset.do.split(' '),
    j = Number(a) || 0
  if (cmd === 'ok' || cmd === 'cancel') {
    $('dialog').close()
    if (cmd === 'ok') accept?.()
    return
  }
  if (cmd === 'climb') {
    autoClimb = true
    return send('act', page === 'dungeon' ? v.cursor : 0)
  }
  if (cmd === 'nextFloor') return nextFloor()
  if (cmd === 'toggleClimb' || cmd === 'stopClimb') {
    clearTimeout(climbTimer)
    autoClimb = !autoClimb
    if (autoClimb) return nextFloor()
    return render()
  }
  if (cmd === 'speed') {
    const now = performance.now(),
      next = replaySpeed === 4 ? 1 : replaySpeed * 2
    trial.at = now - ((now - trial.at) * replaySpeed) / next
    replaySpeed = next
    render()
    return
  }
  if (cmd === 'skip') {
    playback = []
    finish()
    return
  }
  if (cmd === 'zoom') {
    document.body.classList.toggle('zoom')
    return
  }
  if (cmd === 'tab' || cmd === 'go') return go(a, -1, cmd === 'go' && page !== 'home')
  if (cmd === 'back') return back()
  if (cmd === 'shift') return shift(j)
  if (cmd === 'low') {
    low = !low
    localStorage.low = Number(low)
    render()
    return
  }
  if (cmd === 'hero') {
    hero = j
    return go('heroes')
  }
  if (cmd === 'item') return go('item', j)
  if (cmd === 'skill') {
    idx = j
    $('article').scrollTop = 0
    return send()
  }
  if (cmd === 'slice') {
    start = Math.max(0, start + j)
    $('article').scrollTop = 0
    return send()
  }
  if (cmd === 'trial')
    return send(
      'practice',
      Math.max(1, Math.min(100, Math.round(Number($('#level').value) || 1))),
      Number($('#move').value),
    )
  if (cmd === 'pair') link = $('#pair').value.trim()
  if (
    ['local', 'remote', 'pair', 'refund', 'branch', 'forge'].includes(cmd) ||
    (cmd === 'act' &&
      ['shop', 'wheel', 'runebag', 'pets', 'difficulty', 'sets', 'stars'].includes(page))
  ) {
    const hint = {
      local: 'Giữ save trên điện thoại và dừng gửi các thay đổi đang chờ.',
      remote: 'Thay đội hiện tại bằng bản cloud. Bản cũ được giữ trong mục Cloud.',
      pair: 'Tải đội trên cloud và giữ một bản sao đội hiện tại. Chỉ ghép mã do bạn tạo.',
      branch: 'Đổi nhánh đã chọn tốn 1 ngọc kỹ năng.',
    }
    return modal('Xác nhận', hint[cmd] || button.textContent, () => send(cmd, j, Number(b)))
  }
  if (cmd === 'equip') {
    page = 'bag'
    const prev = stack.pop()
    start = prev?.start || 0
    restoreScroll = prev?.scroll
  }
  send(cmd, j, Number(b))
})
let touch = 0,
  tap = 0
$('article').ontouchstart = (e) => (touch = e.touches[0].clientX)
$('article').ontouchend = (e) => {
  const d = e.changedTouches[0].clientX - touch
  if (!busy && page === 'heroes' && Math.abs(d) > 80) shift(d > 0 ? -1 : 1)
}
$('#battle').onclick = () => {
  const t = Date.now()
  if (t - tap < 380) document.body.classList.toggle('zoom')
  tap = t
}
function fail(text) {
  deferred = null
  busy = false
  if ($('#boot')) $('#boot p').textContent = text
  else modal('Không thể thực hiện', text)
}
worker.onerror = (e) => fail(e.message)
worker.onmessage = ({ data: r }) => {
  if (r.error) {
    stopClimb()
    return fail(r.error)
  }
  if (r.download) {
    busy = false
    const a = document.createElement('a')
    a.download = 'afk-' + Date.now() + '.json'
    a.href = URL.createObjectURL(new Blob([r.download], { type: 'application/json' }))
    a.click()
    setTimeout(() => URL.revokeObjectURL(a.href), 60000)
    return
  }
  state = r
  $('#cloud').textContent = r.status
  if (!r.view) {
    if (r.cancelled) {
      deferred = null
      busy = false
      toast('Save đã thay đổi. Hãy kiểm tra lại trước khi thao tác.')
    }
    if (r.refresh && !busy) {
      if (r.replaced) {
        stopClimb()
        trial = null
        playback = []
        $('dialog').close()
        deferred = null
        page = 'home'
        stack = []
        idx = -1
      }
      send()
    }
    return
  }
  busy = false
  v = r.view
  idx = v.idx
  if (page === 'bag') start = v.start ?? 0
  clock = performance.now()
  if (r.linked) link = ''
  if (!v.heroes.some((h) => h.id === hero)) hero = v.heroes[0].id
  if (page !== 'home' && !v.replays.length) stopClimb()
  if (v.replays.length) {
    climb = v.climb
    if (!climb) autoClimb = false
    playback = v.replays.slice()
    summary = r.msg
    r.msg = ''
    replaySpeed = 1
    trial = { ...playback.shift(), at: clock }
    page = 'home'
    stack = []
  }
  render()
  if (loaded && $('#boot')) {
    drawOnce()
    $('#boot')?.remove()
  }
  if (r.away) modal('Mừng bạn trở lại', r.away.replace('C nhận', 'Nhận'))
  else if (r.msg) {
    if (r.msg.includes('\n') || r.msg.length > 100) modal('Kết quả', r.msg)
    else toast(r.msg)
  }
  // Do not apply a queued command to a different revision after cloud sync. Navigation is safe.
  const nav = /^(go |tab |back|ok|cancel|hero |shift |skill |item )/
  const pending = deferred && !nav.test(deferred) && refreshRevision !== r.revision ? null : deferred
  deferred = null
  if (pending)
    Array.from(all('[data-do]'))
      .find(
        (b) =>
          b.dataset.do === pending &&
          b.offsetWidth &&
          !b.closest('[inert]') &&
          (!$('dialog').open || b.closest('dialog')),
      )
      ?.click()
}
function finish() {
  if (playback.length) trial = { ...playback.shift(), at: performance.now() }
  else {
    const msg = summary || (trial.win ? 'Luyện tập · Thắng' : 'Luyện tập · Thua')
    trial = null
    if (autoClimb && climb) climbTimer = setTimeout(nextFloor, 1200)
    if (!climb && msg.length > 80) modal('Kết quả', msg)
    else toast(msg)
  }
  render()
}
const environment = $('#environment')
const creatures = $('#creatures')
BattleWorld.themes.forEach(({ name }, i) => environment.add(new Option(name, i)))
if (['classic', 'local', 'chibi'].includes(localStorage.creatures))
  creatures.value = localStorage.creatures
creatures.onchange = () => {
  localStorage.creatures = creatures.value
  drawOnce()
}
environment.onchange = () => drawOnce()
function drawOnce() {
  last = -1000
  draw(performance.now(), true)
}
// Preserve the native battlefield and the terminal HUD's separate pixel grids.
const field = Object.assign(document.createElement('canvas'), { width: 1440, height: 600 })
const hud = Object.assign(document.createElement('canvas'), { width: 1520, height: 630 })
const sumHP = (values) => values.reduce((total, value) => total + value, 0)
function draw(t, once = false) {
  if (!once) requestAnimationFrame(draw)
  if (!loaded || !v || t - last < (low ? 120 : 15)) return
  last = t
  if (trial && (t - trial.at) * replaySpeed > trial.duration * 1000 + 700) finish()
  // A frame timestamp may predate a worker reply or a replay transition.
  const f = trial || v,
    time = Math.max(0, trial
      ? ((t - trial.at) * replaySpeed) / 1000
      : Math.min(v.duration, v.elapsed + (t - clock) / 1000))
  const zone = trial ? trial.zone : v.monster,
    boss = f.boss,
    c = field.getContext('2d')
  c.setTransform(1, 0, 0, 1, 0, 0)
  c.imageSmoothingEnabled = false
  const theme = environment.value === '-1' ? zone : Number(environment.value)
  const { frames, party: lineup, monster, win, bram_casts, variants, iris, bramEffects } = f
  const scene = Chibi.plan({
    t, time, low, theme, mode: creatures.value, frames, party: lineup, monster, win, boss,
    bram_casts, variants, iris, bramEffects, companion: v.companion,
  })
  if (!scene) return
  const { targets, mobs, eventCount, floating } = scene
  const events = frames.slice(0,eventCount)
  const [,hp,,mana] = events.at(-1)
  BattleWorld.draw(c, theme, t, low, events, time, targets, lineup)
  for (let i=0;i<3;i++) {
    if ($('#hp'+i)) {
      $('#hp'+i).value = hp[i]/Math.max(1,frames[0][1][i])
      $('#mp'+i).value = mana[i]
    }
  }
  c.drawImage(sprite('scene',scene),0,0,field.width,field.height)
  const overlay = hud.getContext('2d')
  overlay.clearRect(0, 0, hud.width, hud.height)
  const party = f.party.map((h) => v.heroes.find((a) => a.id === h))
  paintHud(
    overlay,
    {
      stage: f.stage ?? v.stage,
      zoneName: f.zoneName ?? v.zone,
      position: boss || trial ? null : [Math.floor(v.waves / 5) + 1, (v.waves % 5) + 1],
      boss,
      phase: events.at(-1)[7] || 1,
      mobs,
      enemy: sumHP(mobs) / Math.max(1, sumHP(f.frames[0][2])),
      clock: Math.round(time * 1000),
      duration: Math.round(f.duration * 1000),
      name: f.label || v.foe,
      heroes: f.party,
      levels: party.map((a) => a?.level ?? 1),
      hp: hp.map((value, i) => value / Math.max(1, f.frames[0][1][i])),
      mana: mana.map((value) => value / 100),
    },
    null,
    party.map((a) => a?.name ?? ''),
    zone,
    floating,
  )
  const screen = $('#battle').getContext('2d')
  screen.imageSmoothingEnabled = false
  screen.drawImage(field, 0, 0)
  screen.drawImage(hud, 0, 0, 1520, 530, 0, 0, 1440, 502)
  screen.drawImage(hud, 0, 530, 1520, 100, 0, 600, 1440, 96)
  const trail = $('#trail')
  if (trail && v.runner) {
    const [who, seconds, route] = v.runner
    const step = low || seconds === 0 ? 0 : who <= 3 ? Math.floor(t * .024) % 64 : Math.floor(t / 120) % 8
    const trailKey = [who, route, step, v.heroes.find(a => a.id === who)?.skin].join(':')
    if (trail.dataset.step !== trailKey) {
      Chibi.expedition(trail.getContext('2d'), who, route, step, pixelCast.dye(who))
      trail.dataset.step = trailKey
    }
  }
  if ($('#pet') && v.petArt) {
    const pen = $('#pet').getContext('2d')
    pen.clearRect(0, 0, 96, 96)
    pen.imageSmoothingEnabled = false
    pen.drawImage(Chibi.pet(...v.petArt, low ? 0 : Math.floor(t / 400) % 2), 0, 0, 96, 96)
  }
  const p = $('#portrait')
  if (p) {
    const pen = p.getContext('2d')
    pen.clearRect(0, 0, 192, 144)
    pen.imageSmoothingEnabled = false
    if ((hero === 2 || hero === 3) && t < attack && !low) {
      const look = v.heroes.find(a => a.id === hero)
      pen.drawImage(sprite(hero === 2 ? 'Sora' : 'Elin',['attack',Math.floor((t-attack+300)*.2),look]), 0, 12, 192, 120)
      return
    }
    if (hero === 1 && t < attack && !low) {
      const look = v.heroes.find(a => a.id === 1)
      pen.drawImage(sprite('Iris',['shot00',Math.floor((t-attack+300)*.16),look,pixelCast.dye(1)]), 0, 12, 192, 120)
      return
    }
    if (hero === 0 && t < attack && !low) {
      const look = v.heroes.find(a => a.id === 0)
      pen.drawImage(sprite('Bram',['attack',32+Math.floor((t-attack+300)*.04),look,pixelCast.dye(0)]), 0, 12, 192, 120)
      return
    }
    pen.drawImage(
      hero <= 3 ? Chibi.portrait(hero, pixelCast.dye(hero), low ? 0 : t)
        : Chibi.hero(hero, t < attack ? 2 : 0, low ? 0 : Math.floor(t / 320) % 2, pixelCast.dye(hero)),
      32,
      8,
      128,
      128,
    )
  }
}
renderReady
  .then((renderer) => {
    painter = renderer
    loaded = true
    if (v) {
      render()
      drawOnce()
      $('#boot')?.remove()
    }
    requestAnimationFrame(draw)
  })
  .catch(() => fail('Không tải được sprite. Hãy tải lại khi có mạng.'))
if ('serviceWorker' in navigator)
  navigator.serviceWorker
    .register('./sw.js')
    .then(() => navigator.serviceWorker.ready)
    .then(() => (offline = true))
    .catch(() => toast('Không thể lưu bản offline'))
send()
setInterval(() => {
  if (v && !busy && !trial && !autoClimb && !document.hidden && !$('dialog').open) send()
}, 1500)
document.addEventListener('visibilitychange', () => {
  if (document.hidden) {
    clearTimeout(climbTimer)
    autoClimb = false
  } else if (!busy) send('sync')
})
window.addEventListener('online', () => {
  if (!busy) send('sync')
})
