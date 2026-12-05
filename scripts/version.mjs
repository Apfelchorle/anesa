#!/usr/bin/env node
/**
 * Keep the app/release version in sync across:
 *   - package.json
 *   - src-tauri/Cargo.toml ([package] version)
 *   - src-tauri/tauri.conf.json
 *   - src-tauri/Cargo.lock (hayase-tauri package)
 *
 * The interface version (interface/package.json) tracks the upstream vendored
 * UI and is intentionally independent.
 *
 * Usage:
 *   node scripts/version.mjs --check
 *   node scripts/version.mjs --set 6.5.69
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'

const root = resolve(import.meta.dirname, '..')
const paths = {
  package: resolve(root, 'package.json'),
  cargo: resolve(root, 'src-tauri/Cargo.toml'),
  tauri: resolve(root, 'src-tauri/tauri.conf.json'),
  lock: resolve(root, 'src-tauri/Cargo.lock')
}

const semverPattern = /^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$/

function fail (message) {
  console.error(`version: ${message}`)
  process.exit(1)
}

function readJson (path) {
  return JSON.parse(readFileSync(path, 'utf8'))
}

function packageSection (text, path) {
  const start = text.indexOf('[package]')
  if (start === -1) fail(`[package] not found in ${path}`)
  const next = text.indexOf('\n[', start + 1)
  const end = next === -1 ? text.length : next
  return { start, end, body: text.slice(start, end) }
}

function readCargoVersion (path) {
  const { body } = packageSection(readFileSync(path, 'utf8'), path)
  const match = body.match(/^version = "([^"]+)"/m)
  if (!match) fail(`version not found in ${path} [package]`)
  return match[1]
}

function replaceCargoVersion (path, version) {
  const text = readFileSync(path, 'utf8')
  const { start, end, body } = packageSection(text, path)
  if (!/^version = "[^"]+"/m.test(body)) fail(`version not found in ${path} [package]`)
  const updated = body.replace(/^version = "[^"]+"/m, `version = "${version}"`)
  writeFileSync(path, text.slice(0, start) + updated + text.slice(end))
}

function readLockVersion (path) {
  const text = readFileSync(path, 'utf8')
  const match = text.match(/\[\[package\]\]\nname = "hayase-tauri"\nversion = "([^"]+)"/)
  if (!match) fail('hayase-tauri package not found in Cargo.lock')
  return match[1]
}

function replaceLockVersion (path, version) {
  const text = readFileSync(path, 'utf8')
  const pattern = /(\[\[package\]\]\nname = "hayase-tauri"\nversion = ")[^"]+(")/
  if (!pattern.test(text)) fail('hayase-tauri package not found in Cargo.lock')
  writeFileSync(path, text.replace(pattern, (_match, before, after) => `${before}${version}${after}`))
}

function replaceJsonVersion (path, version) {
  const text = readFileSync(path, 'utf8')
  if (!/"version"\s*:\s*"[^"]+"/.test(text)) fail(`version not found in ${path}`)
  writeFileSync(path, text.replace(/("version"\s*:\s*")[^"]+(")/, (_match, before, after) => `${before}${version}${after}`))
}

function readVersions () {
  return {
    'package.json': readJson(paths.package).version,
    'src-tauri/Cargo.toml': readCargoVersion(paths.cargo),
    'src-tauri/tauri.conf.json': readJson(paths.tauri).version,
    'src-tauri/Cargo.lock': readLockVersion(paths.lock)
  }
}

const [command, value] = process.argv.slice(2)

if (command === '--check') {
  const versions = readVersions()
  const expected = versions['src-tauri/tauri.conf.json']
  const mismatched = Object.entries(versions).filter(([, version]) => version !== expected)

  if (mismatched.length > 0) {
    console.error(`version: app version mismatch (expected ${expected} from tauri.conf.json):`)
    for (const [file, version] of mismatched) console.error(`  ${file}: ${version}`)
    process.exit(1)
  }

  console.log(`version: app version ${expected} is consistent`)
} else if (command === '--set') {
  if (!value || !semverPattern.test(value)) {
    fail('usage: node scripts/version.mjs --set <major.minor.patch>')
  }

  replaceJsonVersion(paths.package, value)
  replaceCargoVersion(paths.cargo, value)
  replaceJsonVersion(paths.tauri, value)
  replaceLockVersion(paths.lock, value)
  console.log(`version: app version set to ${value}`)
} else {
  fail('usage: node scripts/version.mjs --check | --set <major.minor.patch>')
}
