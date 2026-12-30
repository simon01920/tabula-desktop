// SPDX-License-Identifier: AGPL-3.0-only
import { invoke } from '@tauri-apps/api/core'
import * as tests from './tests.js'

const { test, args } = await invoke('config')
const errors = []
addEventListener('error', e => errors.push(String(e.message)))
addEventListener('unhandledrejection', e => errors.push(String(e.reason?.stack ?? e.reason)))
let result
const started = performance.now()
try {
  result = await tests[test](args)
} catch (error) {
  result = { pass: false, crashed: String(error?.stack ?? error) }
}
if (result) {
  await invoke('report', { name: args.report ?? test, value: {
    test, args, ...result, uncaught: errors.slice(0, 10), uncaughtCount: errors.length,
    seconds: Math.round((performance.now() - started) / 100) / 10, userAgent: navigator.userAgent } })
  await invoke('exit', { code: result.pass === false ? 1 : 0 })
}
