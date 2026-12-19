// The game runs in afk-core (Rust, built for WebAssembly by tools/build_wasm.py):
// afk_mobile is the old bridge.py run/candidate/restore, so no Python runtime loads.
importScripts('core.js')
let lastIdleUpload = Date.now(),
  db,
  core,
  stream = null,
  current,
  queue = Promise.resolve(),
  network = false,
  lastPoll = 0,
  status = ''
const ready = (async () => {
  core = await AfkCore.load('afk_core.wasm')
  db = await new Promise((resolve, reject) => {
    const q = indexedDB.open('afk-sh-mobile', 1)
    q.onupgradeneeded = () => q.result.createObjectStore('party')
    q.onsuccess = () => resolve(q.result)
    q.onerror = () => reject(q.error)
  })
  current = await new Promise((resolve, reject) => {
    const q = db.transaction('party').objectStore('party').get('active')
    q.onsuccess = () => resolve(q.result || { seq: 0 })
    q.onerror = () => reject(q.error)
  })
})()
function commit(next) {
  return new Promise((resolve, reject) => {
    const tx = db.transaction('party', 'readwrite'),
      store = tx.objectStore('party')
    const q = store.get('active')
    q.onsuccess = () => {
      if ((q.result?.seq || 0) !== current.seq) {
        tx.abort()
        return
      }
      next.seq = current.seq + 1
      store.put(next, 'active')
    }
    tx.oncomplete = () => {
      current = next
      resolve()
    }
    tx.onabort = () =>
      reject(new Error('Không lưu được. Kiểm tra dung lượng hoặc tải lại nếu đã chơi ở tab khác.'))
  })
}
function entropy(n) {
  return Array.from(crypto.getRandomValues(new Uint32Array(n)))
}
function mobile(request) {
  const text = core.callText('afk_mobile', JSON.stringify(request))
  if (text === undefined) {
    core.reload()
    throw Error('Lỗi lõi trò chơi. Hãy tải lại trang.')
  }
  if (text === null) throw Error('Lõi trò chơi từ chối yêu cầu')
  return JSON.parse(text)
}
// bridge.py's functions: the random stream lives on between calls, like Python's
function call(name, ...args) {
  if (name === 'candidate') {
    const [payload, rev, save, op] = args
    return mobile({ do: 'candidate', payload, rev, save, op }).out
  }
  if (name === 'restore') return mobile({ do: 'restore', payload: args[0] }).out
  const [save, request] = args
  const reply = mobile({
    save,
    request: JSON.parse(request),
    now: Date.now() / 1000,
    random: stream,
    seed: stream ? undefined : entropy(16).map((w) => w.toString(16).padStart(8, '0')).join(''),
    fresh: entropy(8),
  })
  stream = reply.random
  if (reply.out.error) throw Error('Lỗi: ' + reply.out.error)
  return JSON.stringify(reply.out)
}
async function rpc(config, name, data) {
  if (!/^https:\/\/[a-z0-9]+\.supabase\.co$/.test(config.url)) throw Error('Sai địa chỉ Supabase')
  const controller = new AbortController(),
    timeout = setTimeout(() => controller.abort(), 9000)
  try {
    const res = await fetch(config.url + '/rest/v1/rpc/' + name, {
      method: 'POST',
      redirect: 'error',
      credentials: 'omit',
      cache: 'no-store',
      headers: { apikey: config.key, 'Content-Type': 'application/json' },
      body: JSON.stringify(data),
      signal: controller.signal,
    })
    if (!res.ok) throw Error('Supabase HTTP ' + res.status)
    return await res.json()
  } finally {
    clearTimeout(timeout)
  }
}
function enqueue(fn) {
  queue = queue.then(fn).catch((e) => {
    console.error(e)
    postMessage({ error: String(e.message).slice(-260) })
  })
}
function state() {
  return {
    revision: current.rev,
    linked: !!current.config,
    backup: !!current.backup,
    conflict: !!current.conflict,
    status: current.conflict
      ? 'Xung đột'
      : !current.config
        ? 'Trên máy'
        : status || (current.pending ? 'Chờ gửi' : 'Đã đồng bộ'),
  }
}
function poll(force = false) {
  if (!current.config || current.conflict || network || (!force && Date.now() - lastPoll < 30000))
    return
  lastPoll = Date.now()
  const { config, pending, rev, payload } = current
  const candidate = pending ? call('candidate', payload, rev, pending.save, pending.op) : null
  network = true
  rpc(config, 'afk_sync', { pairing: config.secret, known: rev, candidate })
    .then((result) =>
      enqueue(async () => {
        network = false
        if (current.config !== config) return
        status = ''
        const next = { ...current }
        let replaced = false
        if (result.ok) {
          next.rev = result.revision
          next.payload = candidate
          if (pending === current.pending) next.pending = null
        } else if (result.revision !== rev) {
          const [save, op] = JSON.parse(call('restore', result.payload))
          if (pending && op === pending.op) {
            if (pending === current.pending) next.pending = null
          } else if (current.pending) {
            next.conflict = { save, rev: result.revision, payload: result.payload }
          } else {
            next.save = save
            replaced = true
          }
          if (!next.conflict) {
            next.rev = result.revision
            next.payload = result.payload
          }
        } else {
          postMessage(state())
          if (current.pending) poll(true)
          return
        }
        await commit(next)
        postMessage({ ...state(), refresh: true, replaced })
        if (next.pending) poll(true)
      }),
    )
    .catch(() =>
      enqueue(() => {
        network = false
        if (current.config === config) {
          status = 'Mất kết nối'
          postMessage(state())
        }
      }),
    )
}
async function pair(link) {
  const token = link.split('#pair=').pop().trim()
  const [project, key, ticket, pad] = JSON.parse(atob(token))
  if (!/^[a-f0-9]{64}$/.test(ticket) || !/^[a-f0-9]{64}$/.test(pad)) throw Error('Mã không hợp lệ')
  const config = { url: 'https://' + project + '.supabase.co', key }
  const cipher = await rpc(config, 'afk_redeem', { ticket })
  if (!/^[a-f0-9]{64}$/.test(cipher)) throw Error('Mã hết hạn hoặc đã dùng')
  config.secret = Array.from(cipher, (x, i) =>
    (parseInt(x, 16) ^ parseInt(pad[i], 16)).toString(16),
  ).join('')
  const { revision: rev, payload } = await rpc(config, 'afk_sync', {
    pairing: config.secret,
    known: -1,
    candidate: null,
  })
  const [save] = JSON.parse(call('restore', payload))
  await commit({ save, backup: current.save, rev, payload, config })
  status = ''
}
onmessage = ({ data: r }) =>
  enqueue(async () => {
    await ready
    const cmd = r.cmd
    if (cmd === 'export' || cmd === 'backup') {
      postMessage({ download: cmd === 'export' ? current.save : current.backup })
      return
    }
    if (cmd === 'pair') {
      if (current.config) throw Error('Đã ghép đội')
      try {
        await pair(r.link)
      } catch {
        throw Error('Ghép thất bại. Kiểm tra mạng, mã ghép và SQL. Mã chỉ dùng một lần.')
      }
    }
    if (cmd === 'local') await commit({ save: current.save, backup: current.backup })
    if (cmd === 'remote' && current.conflict)
      await commit({
        ...current,
        ...current.conflict,
        backup: current.save,
        pending: null,
        conflict: null,
      })
    if (
      cmd &&
      r.revision !== undefined &&
      current.rev !== r.revision &&
      !['local', 'remote', 'pair', 'sync'].includes(cmd)
    ) {
      postMessage({ ...state(), refresh: true, replaced: true, cancelled: true })
      return
    }
    const result = JSON.parse(call('run', current.save || '', JSON.stringify(r)))
    const next = { ...current, save: result.save }
    const idleDue = !cmd && !next.pending && Date.now() - lastIdleUpload > 60000
    if (
      next.config &&
      !next.conflict &&
      (idleDue || (cmd && !['pair', 'remote', 'sync', 'practice'].includes(cmd)))
    ) {
      lastIdleUpload = Date.now()
      next.pending = { save: result.save, op: crypto.randomUUID() }
    }
    await commit(next)
    postMessage({ ...state(), view: result.view, msg: result.msg, away: result.away })
    poll(!!cmd || idleDue)
  })
