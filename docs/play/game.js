const $ = (s) => document.querySelector(s),
  all = (s) => document.querySelectorAll(s)
const worker = new Worker('worker.js')
let link = location.hash.startsWith('#pair=') ? location.hash.slice(6) : ''
if (link) history.replaceState(null, '', location.pathname)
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
  loaded = false,
  trial,
  clock = 0,
  last = 0,
  attack = -1000,
  noticeTimer,
  accept,
  low = localStorage.low === '1',
  offline = false
const esc = (s) =>
  String(s)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
const num = (n) => n.toLocaleString('vi-VN', { notation: n > 999999 ? 'compact' : 'standard' })
const btn = (text, action, style = '', disabled = false) =>
  `<button class="${style}" data-do="${esc(action)}" ${disabled ? 'disabled' : ''}>${esc(text)}</button>`
const row = (...items) => '<div class="row">' + items.join('') + '</div>'
const desc = (text) => '<p>' + esc(text) + '</p>'
const title = (text) => '<h3>' + esc(text) + '</h3>'
const tabs = [
  ['home', 'Chiến đấu', 'M3 3l5 1 13 16m0-17-5 1L3 20M3 14l6 7m12-7-6 7'],
  ['heroes', 'Tướng', 'M4 20v-9a8 8 0 0 1 16 0v9l-5 1v-8l5-3H4l5 3v8zM12 3v7'],
  ['bag', 'Túi đồ', 'M5 21h14l1-11-4-4H8l-4 4zM9 6V3h6v3M5 13h14m-7 0v3'],
  ['activities', 'Phó bản', 'M3 21V4h4v4h3V4h4v4h3V4h4v17h-6v-5a3 3 0 0 0-6 0v5z'],
  ['menu', 'Menu', 'M3 5h18M3 12h18M3 19h18'],
]
const names = {
  ...Object.fromEntries(tabs),
  cloud: 'Đồng bộ & lưu game',
  item: 'Trang bị',
  journal: 'Nhật ký',
  training: 'Phòng luyện tập',
}
const challenges = [
  'tower',
  'daily',
  'dungeon',
  'trip',
  'world',
  'vault',
  'ruins',
  'mirror',
  'rush',
  'apex',
  'loss',
  'difficulty',
]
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
function go(next, id = -1, remember = true) {
  if (remember && page !== next) stack.push({ page, idx, start, hero })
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
  const choose = row(
    btn('‹', 'shift -1'),
    btn(h.name + ' · ' + h.level, 'go heroes', 'lit'),
    btn('›', 'shift 1'),
  )
  const entries = (list) =>
    v.pages
      .filter(([k]) => list.includes(k))
      .map(([k, n, open, need, ready]) =>
        btn(
          (ready ? '✦ ' : '') + n + (open ? '' : need ? ' · Qua ải ' + need : ' · Chưa mở'),
          'go ' + k,
          'list',
          !open,
        ),
      )
      .join('')
  if (page === 'heroes')
    return (
      choose +
      '<canvas id="portrait" width="192" height="144" aria-label="Xem đòn đánh"></canvas>' +
      row(desc('Công ' + num(h.stats[0]) + '  ·  HP ' + num(h.stats[1])), desc('Lv.' + h.level)) +
      desc('Lên cấp cần ' + num(h.cost[0]) + ' vàng và ' + num(h.cost[1]) + ' EXP') +
      row(btn('Nâng cấp', 'up', 'gold'), btn('Tối đa', 'up 1')) +
      row(btn('Kỹ năng', 'go skill'), btn('Đột phá', 'go ascend')) +
      row(btn('Tủ đồ', 'go wardrobe'), btn('Luyện tập', 'go training')) +
      title('Chọn vị trí trong đội') +
      row(
        ...v.team.map((a, i) =>
          btn(
            i + 1 + ' · ' + (v.heroes.find((b) => b.id === a)?.name || 'Trống'),
            'swap ' + i,
            a === hero ? 'lit' : '',
          ),
        ),
      ) +
      title('Đang mặc') +
      (v.gear.map(([i, name]) => btn(name, 'item ' + i, 'list')).join('') ||
        desc('Mở rương trong Túi đồ để nhận trang bị.')) +
      btn('Mở tướng', 'go quest')
    )
  if (page === 'training')
    return (
      choose +
      desc('Đấu thử một mình với boss. Không tốn chìa, không nhận thưởng.') +
      '<select id="move" aria-label="Chiêu"><option value="0">Chiêu đang dùng</option>' +
      v.moves.map((m, i) => '<option value="' + (i + 1) + '">' + esc(m) + '</option>').join('') +
      '</select><select id="element" aria-label="Hệ"><option value="0">Hệ gốc</option><option value="1">Lửa</option><option value="2">Băng</option><option value="3">Sét</option></select>' +
      '<label>Ải <input id="level" type="number" min="1" max="100" value="' +
      v.frontier +
      '"></label>' +
      btn('Đấu thử', 'trial', 'gold')
    )
  if (page === 'bag')
    return (
      title(v.boxes + ' rương · ' + v.dust + ' bụi') +
      row(
        btn('Mở 1', 'open 1', '', !v.boxes),
        btn('Mở ' + (Math.min(10, v.boxes) || 10), 'open 10', 'gold', !v.boxes),
      ) +
      btn('Mặc đồ tốt nhất', 'best') +
      title('Trang bị · ' + v.size) +
      v.bag
        .map(([i, text, better]) =>
          btn((better ? '↑ ' : '') + text, 'item ' + i, 'list ' + (better ? 'lit' : '')),
        )
        .join('') +
      (start || v.size > 20
        ? row(
            btn('Trước', 'slice -20', '', !start),
            btn('Sau', 'slice 20', '', start + 20 >= v.size),
          )
        : '')
    )
  if (page === 'item')
    return (
      title(v.item) +
      desc(v.info.join('\n')) +
      (v.old ? desc('Đang mặc · ' + v.old) : '') +
      (idx >= 0 ? btn('Trang bị', 'equip', 'gold') : '') +
      title('Xưởng · ' + v.dust + ' bụi') +
      v.options.map((t, i) => btn(t, 'forge ' + i, 'list')).join('')
    )
  if (page === 'activities')
    return btn('Phòng luyện tập', 'go training', 'lit') + entries(challenges)
  if (page === 'menu')
    return (
      row(btn('Cloud', 'go cloud'), btn('Nhật ký', 'go journal')) +
      btn('Tiết kiệm pin · ' + (low ? 'Bật' : 'Tắt'), 'low') +
      title('Đội hình & hoạt động') +
      entries(v.pages.map((p) => p[0]).filter((k) => !challenges.includes(k))) +
      desc(
        'AFK.sh Mobile 1.0 · ' +
          (offline ? 'Sẵn sàng chơi offline' : 'Chưa xác nhận bộ nhớ offline'),
      )
    )
  if (page === 'journal')
    return v.log.slice().reverse().map(desc).join('') || desc('Chưa có sự kiện')
  if (page === 'cloud')
    return (
      title(state.status) +
      (state.linked
        ? (state.conflict
            ? desc('Hai máy đã cùng thay đổi đội. Tải bản trên máy trước khi chọn bản cloud.') +
              btn('Dùng bản cloud', 'remote', 'gold')
            : btn('Đồng bộ ngay', 'sync')) + btn('Ngắt liên kết, giữ đội trên máy', 'local')
        : desc(
            'Chạy afk cloud pair trên máy đã liên kết rồi dán liên kết một lần. Chỉ dùng mã của chính bạn.',
          ) +
          '<textarea id="pair" placeholder="Liên kết ghép đội" autocomplete="off"></textarea>' +
          btn('Ghép đội', 'pair', 'gold')) +
      btn('Tải save hiện tại', 'export') +
      (state.backup ? btn('Tải bản trước khi đổi đội', 'backup') : '') +
      title('Cài trên điện thoại') +
      desc(
        'Safari · Chia sẻ → Thêm vào MH chính.\nChrome · Menu → Cài đặt ứng dụng.\nNên cài trước khi ghép đội vì trình duyệt và ứng dụng có thể lưu riêng.',
      )
    )
  if (!v.panel) return desc('Chưa mở hoạt động này.')
  const [label, opts, info] = v.panel
  let html =
    (['skill', 'wardrobe', 'shop', 'trip', 'orders'].includes(page) ? choose : '') + title(label)
  if (page === 'dungeon')
    html += row(btn('Hầm Rune', 'dungeon 0'), btn('Đền Huy hiệu', 'dungeon 1'))
  if (page === 'skill' && v.detail) {
    return (
      html +
      desc(v.detail.slice(0, 3).join('\n')) +
      row(btn('Học / nâng', 'act ' + idx, 'gold'), btn('Lắp / tháo', 'place')) +
      v.mods
        .map(
          (a, i) =>
            title('Nhánh ' + (i + 1)) +
            a.map((b, k) => btn(b.name + ' · ' + b.desc, 'branch ' + i + ' ' + k, 'list')).join(''),
        )
        .join('') +
      btn('Danh sách kỹ năng', 'skill -1')
    )
  }
  if (page === 'wardrobe' || page === 'pets') {
    const skin = page === 'wardrobe'
    return (
      html +
      (skin ? '<canvas id="look" width="92" height="96"></canvas>' : '<pre id="pet"></pre>') +
      (idx >= 0
        ? row(
            btn(skin ? 'Mặc cả bộ' : 'Chọn / nâng', 'act ' + idx, 'gold'),
            skin ? btn('Chỉ đổi dáng', 'look') : '',
          )
        : '') +
      desc('Chạm vào tên để xem thử') +
      opts.map((o, i) => btn(o, 'skill ' + i, 'list ' + (i === idx ? 'lit' : ''))).join('')
    )
  }
  const clean = (t) => t.replaceAll('Enter', 'Chạm').replaceAll('← →', '‹ ›').replaceAll('  ', ' ')
  if (!['pets', 'wardrobe', 'skill'].includes(page))
    html += desc(info.filter(Boolean).map(clean).join('\n'))
  return (
    html +
    opts
      .map((text, i) => {
        if (page === 'skill' && i > v.skills)
          return btn('Hoàn điểm · ' + v.refund + ' bụi', 'refund')
        if (['album', 'codex', 'report'].includes(page)) return desc(text)
        return btn(clean(text), (page === 'skill' && i < v.skills ? 'skill ' : 'act ') + i, 'list')
      })
      .join('')
  )
}
function ink(n) {
  if (Array.isArray(n)) n = n[0]
  if (n >= 232) return 'hsl(0 0% ' + (8 + (n - 232) * 10) / 2.55 + '%)'
  if (n < 16) return '#ddd'
  const channel = (i) => [0, 95, 135, 175, 215, 255][Math.floor((n - 16) / i) % 6]
  return 'rgb(' + [36, 6, 1].map(channel).join(',') + ')'
}
function render() {
  if (loaded) for (const h of v.heroes) pixelCast.dress(h.id, h.palette)
  $('#home').inert = page !== 'home'
  const active = stack[0]?.page || page
  $('nav').innerHTML = tabs
    .map(
      ([k, n, path]) =>
        `<button data-do="tab ${k}" class="${active === k ? 'lit' : ''}"><svg viewBox="0 0 24 24" stroke="currentColor" stroke-width="2" fill="none" stroke-linejoin="round"><path d="${path}"/></svg>${n}</button>`,
    )
    .join('')
  $('#wallet').innerHTML =
    '<b>◉ ' +
    num(v.gold) +
    ' G</b><span>✦ ' +
    num(v.xp) +
    ' EXP</span><span>◆ ' +
    num(v.coins) +
    ' xu</span>'
  $('#zone').textContent = v.zone
  $('#stage').textContent = trial
    ? trial.label
    : 'ẢI ' + v.stage + ' / 100  ·  ' + (v.boss ? 'BOSS ' : '') + v.foe.toUpperCase()
  $('#fight').innerHTML = trial
    ? btn('Tốc độ ×' + replaySpeed, 'speed') + btn('Kết thúc', 'skip')
    : btn(v.pin ? 'Ải ' + v.pin : 'Chọn ải', 'go stage') +
      btn('Auto ' + (v.auto ? '●' : '○'), 'auto', v.auto ? 'lit' : '') +
      btn('Boss · ' + v.keys + ' chìa', 'boss', 'gold')
  $('#home').innerHTML =
    '<div class="between"><b>Đội hình</b><small>' +
    num(v.kills) +
    ' quái đã hạ</small></div>' +
    row(
      ...v.party.map((id, i) => {
        const h = v.heroes.find((a) => a.id === id)
        return h
          ? `<button class="hero" data-do="hero ${id}"><canvas width="60" height="64"></canvas>${esc(h.name)}<small>Lv.${h.level}</small><progress id="hp${i}" max="1"></progress><progress id="mp${i}" class="mp" max="100"></progress></button>`
          : btn('＋ Mở tướng', 'go quest', 'hero')
      }),
    ) +
    `<div class="reward"><div><b>▣ Rương AFK · ${v.pending}</b><br><small>${new Date(v.seconds * 1000).toISOString().slice(11, 19)} · ${v.boxes} trong kho</small></div>${v.pending ? btn('Nhận ngay', 'claim', 'gold') : btn('Mở kho', 'tab bag', 'gold')}</div>` +
    btn('Nhiệm vụ mở tướng   ›', 'go quest', 'between')
  if (loaded)
    all('.hero canvas').forEach((canvas) => {
      const h = Number(canvas.parentElement.dataset.do.split(' ')[1])
      const ctx = canvas.getContext('2d')
      ctx.imageSmoothingEnabled = false
      ctx.drawImage(Chibi.hero(h, 0, 0, pixelCast.dye(h)), -2, 0, 64, 64)
    })
  $('article').hidden = page === 'home'
  if (page !== 'home') {
    $('#title').textContent = names[page] || v.pages.find((a) => a[0] === page)?.[1]
    const area = $('#pair')
    if (area && document.activeElement === area && !state.linked) return
    if (area && !state.linked) link = area.value
    const html = panel()
    if ($('#content').dataset.last !== html) {
      $('#content').innerHTML = html
      $('#content').dataset.last = html
      if ($('#pair')) $('#pair').value = link
    }
    if ($('#look') && v.preview) {
      const pen = $('#look').getContext('2d')
      pen.clearRect(0, 0, 92, 96)
      v.preview.forEach((line, y) =>
        line.forEach((n, x) => {
          if (n !== null) {
            pen.fillStyle = ink(n)
            pen.fillRect(x, y, 1, 1)
          }
        }),
      )
    }
  }
}
document.addEventListener('click', (e) => {
  if (e.target.id === 'portrait') attack = performance.now() + 300
  const button = e.target.closest('button')
  if (!button) return
  if (busy) {
    if (/^(go |tab |back|ok|cancel|hero |shift |skill |item )/.test(button.dataset.do))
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
    stack.pop()
    start = 0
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
  busy = false
  if ($('#boot')) $('#boot p').textContent = text
  else modal('Không thể thực hiện', text)
}
worker.onerror = (e) => fail(e.message)
worker.onmessage = ({ data: r }) => {
  if (r.error) return fail(r.error)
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
      busy = false
      toast('Save đã thay đổi. Hãy kiểm tra lại trước khi thao tác.')
    }
    if (r.refresh && !busy) {
      if (r.replaced) {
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
  clock = performance.now()
  if (r.linked) link = ''
  if (!v.heroes.some((h) => h.id === hero)) hero = v.heroes[0].id
  if (v.replays.length) {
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
  const pending = deferred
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
    if (msg.length > 80) modal('Kết quả', msg)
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
  const f = trial || v,
    time = trial
      ? ((t - trial.at) * replaySpeed) / 1000
      : Math.min(v.duration, v.elapsed + (t - clock) / 1000)
  const zone = trial ? trial.zone : v.monster,
    boss = f.boss,
    c = field.getContext('2d')
  c.setTransform(1, 0, 0, 1, 0, 0)
  c.imageSmoothingEnabled = false
  const theme = environment.value === '-1' ? zone : Number(environment.value)
  const events = f.frames.filter((a) => a[0] <= time),
    [, hp, mobs, mana] = events.at(-1)
  // Reserve each slot for the whole wave, including after a knockout.
  const count = f.frames[0][2].length
  const gap = Math.min(37, 136 / Math.max(1, count - 1))
  const right = count === 3 ? 276 : 286
  const left = right - (count - 1) * gap
  const offset = Chibi.march(left, time, boss, low)
  const bar = Math.min(110, Math.floor(gap * 4))
  const pos = [
    [109, 102],
    [60, 102],
    [23, 102],
    ...mobs.map((_, i) => (boss ? [236, 102] : [left + i * gap + offset, i % 2 ? 99 : 102])),
  ]
  const region = creatures.value === 'local' ? theme : -1
  const targets = pos.map(([x, y], i) => {
    const up = i < 3 ? 0 : Chibi.flightHeight(f.monster, t, i, low, region)
    return [x, y - (up * 563) / 1000]
  })
  BattleWorld.draw(c, theme, t, low, events, time, targets, f.party)
  // Keep the original battle coordinates for motion, bars, projectiles and labels.
  c.setTransform(c.canvas.width / 1520, 0, 0, c.canvas.height / 563, 0, 0)
  const front = [],
    fx = [],
    s = {
      paintHero: Chibi.actor,
      clock: t,
      ranks: [0, 0, 0],
      hp,
      reduced: low,
      victory: f.win && time >= f.duration - 0.25 ? 250 : -1,
    }
  for (let i = pos.length - 1; i >= 0; i--) {
    const act = f.frames.findLast((a) => a[4] === i && a[0] < time + 0.45 && a[0] > time - 0.55)
    const hurt = events.findLast((a) => a[5].some((x) => x[0] === i && x[1] < 0))
    const hit = hurt ? (time - hurt[0]) * 1000 : 9999,
      d = act ? (time - act[0]) * 1000 : 999
    const [x, y] = pos[i]
    if (i >= 3) {
      if (!mobs[i - 3] && hit > 180) continue
      if (creatures.value === 'classic') {
        pixelCast.monster(c, f.monster, d, hit, t, i, x, targets[i][1], boss, false, false, 5, low)
      } else {
        Chibi.monster(c, f.monster, d, hit, t, i, x, y, boss, offset, low, region)
      }
      c.fillStyle = '#200f24'
      c.fillRect(x * 5 - bar / 2 - 2, y * 5 + 16, bar + 4, 12)
      c.fillStyle = '#ff776d'
      c.fillRect(x * 5 - bar / 2, y * 5 + 18, (bar * mobs[i - 3]) / f.frames[0][2][i - 3], 8)
    } else {
      const h = f.party[i]
      if (h < 0) continue
      const target = act?.[5][0]?.[0] ?? 3
      const a = act ? { age: d, skill: act[6], target, variant: f.variants[i][act[6]] || 0 } : null
      pixelCast.actor(
        c,
        h,
        i,
        a,
        hit,
        s,
        pos[target][0],
        targets[target][1],
        x,
        '#ffd57d',
        [0, 4, 6, 8, 9].includes(h),
        5,
        pos,
        fx,
        front,
      )
      if ($('#hp' + i)) {
        $('#hp' + i).value = hp[i] / f.frames[0][1][i]
        $('#mp' + i).value = mana[i]
      }
    }
  }
  front.forEach((fn) => fn())
  if (!low)
    for (const [h, a, x, y, u, w] of fx) {
      if (a.age > 0 || a.age < -240 || x > u - 40) continue
      const q = 1 + a.age / 240
      c.fillStyle = a.skill ? '#ad95ff' : '#ffe085'
      c.fillRect(
        5 * (x + (u - x) * q),
        5 * (y - 18) - Math.sin(q * Math.PI) * 38,
        62,
        a.skill ? 17 : 6,
      )
    }
  c.font = 'bold 42px system-ui'
  c.textAlign = 'center'
  c.lineWidth = 8
  c.strokeStyle = '#0b1025'
  // Reserve a separate line when rapid hits or skill names share a target.
  const labels = []
  function label(text, x, y, color) {
    const half = c.measureText(text).width / 2 + 8
    x = Math.max(half, Math.min(1520 - half, x))
    const free = (row) =>
      labels.every((l) => Math.abs(l.x - x) >= half + l.half || Math.abs(l.y - row) >= 50)
    for (const offset of [0, -52, 52, -104, 104, -156, 156, -208]) {
      const row = y + offset
      if (row >= 126 && row <= 335 && free(row)) {
        y = row
        break
      }
    }
    labels.push({ x, y, half })
    PixelHUD.floating(c, text, x, y, 5, color, Math.ceil(half * 2))
  }
  for (const [at, , , , actor, hits, skill] of events.slice(-6)) {
    const age = time - at
    if (age > 0.55) continue
    if (skill && actor >= 0) label(skill, Math.max(125, pos[actor][0] * 5), 155, '#ffe89a')
    for (const [target, n, mark] of hits)
      label(
        n + mark,
        pos[target][0] * 5,
        235 - age * 120,
        n > 0 ? '#79ffbb' : mark ? '#ffe17a' : 'white',
      )
  }
  const overlay = hud.getContext('2d')
  overlay.clearRect(0, 0, hud.width, hud.height)
  const party = f.party.map((h) => v.heroes.find((a) => a.id === h))
  PixelHUD.draw(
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
  )
  const screen = $('#battle').getContext('2d')
  screen.imageSmoothingEnabled = false
  screen.drawImage(field, 0, 0)
  screen.drawImage(hud, 0, 0, 1520, 530, 0, 0, 1440, 502)
  screen.drawImage(hud, 0, 530, 1520, 100, 0, 600, 1440, 96)
  if ($('#pet') && v.petArt) {
    const pet = $('#pet'),
      phase = low ? 0 : Math.floor(t / 400) % 2
    if (pet.dataset.phase != phase || pet.dataset.index != idx) {
      pet.dataset.phase = phase
      pet.dataset.index = idx
      pet.innerHTML = v.petArt[phase]
        .map(([line, colors]) =>
          [...line]
            .map((ch, i) =>
              colors[i]
                ? '<span style="color:' + ink(colors[i]) + '">' + esc(ch) + '</span>'
                : esc(ch),
            )
            .join(''),
        )
        .join('\n')
    }
  }
  const p = $('#portrait')
  if (p) {
    const pen = p.getContext('2d')
    pen.clearRect(0, 0, 192, 144)
    pen.drawImage(
      ...pixelCast.hero(hero, { age: t - attack }, 999, { clock: t }, 0),
      0,
      0,
      192,
      144,
    )
  }
}
loadCast(
  'bram iris dusk dawn wild night lords myth sora'.split(' ').map((x) => 'cast-' + x + '.png'),
)
  .then(() => {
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
  if (v && !busy && !document.hidden && !$('dialog').open) send()
}, 1500)
document.addEventListener('visibilitychange', () => {
  if (!document.hidden && !busy) send('sync')
})
window.addEventListener('online', () => {
  if (!busy) send('sync')
})
