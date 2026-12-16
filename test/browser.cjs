const { chromium } = require('playwright-core')
const { spawn } = require('node:child_process')
const { createInterface } = require('node:readline')
const { join } = require('node:path')

exports.engine = function (t, env = process.env) {
  const target = process.env.CARGO_TARGET_DIR || join(__dirname, '../src-tauri/target')
  const engine = spawn(join(target, 'debug/studydesk'), ['--engine'], { env })
  t.after(() => engine.stdin.end())
  const lines = createInterface({ input: engine.stdout })[Symbol.asyncIterator]()
  async function call(op, args = {}) {
    engine.stdin.write(JSON.stringify({ op, args }) + '\n')
    const response = JSON.parse((await lines.next()).value)
    if (response.Err) throw Error(response.Err)
    return response.Ok
  }
  return call
}

exports.app = async function (t, call) {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || '/usr/bin/chromium' })
  t.after(() => browser.close())
  const page = await browser.newPage()
  page.setDefaultTimeout(4000)
  await page.exposeFunction('engineCall', call)
  await page.addInitScript(() => {
    window.desk = { call: window.engineCall, beforeClose: () => () => {} }
  })
  await page.route('**/*', (route) => {
    const url = new URL(route.request().url())
    if (url.origin !== 'http://localhost') return route.abort()
    return route.fulfill({
      path: join(__dirname, '../dist', url.pathname === '/' ? 'index.html' : url.pathname),
    })
  })
  await page.goto('http://localhost/')
  return page
}
