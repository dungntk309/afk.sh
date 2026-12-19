// Replay recorded afk-core calls on the WASM build and print each output.
// node tools/wasm_replay.cjs core.wasm calls.json > outputs.json
// calls.json: [[name, inputText], ...]; outputs: [outputText | null | "<trap>"]
const fs = require('fs');
const path = require('path');
const { Core } = require(path.join(__dirname, '..', 'mobile', 'src', 'core.js'));

(async () => {
  const [wasm, calls] = process.argv.slice(2);
  const core = await Core.load(fs.readFileSync(wasm));
  const out = [];
  for (const [name, text] of JSON.parse(fs.readFileSync(calls, 'utf8'))) {
    const result = core.callText(name, text);
    if (result === undefined) {
      out.push('<trap> ' + String(core.broken));
      await core.reload();
    } else out.push(result);
  }
  process.stdout.write(JSON.stringify(out));
})();
