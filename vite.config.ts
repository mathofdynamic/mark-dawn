import { defineConfig } from 'vite'
import { readFileSync } from 'node:fs'
import preact from '@preact/preset-vite'

export default defineConfig({
  plugins: [preact()],
  define: { __VERSION__: JSON.stringify(JSON.parse(readFileSync('package.json', 'utf8')).version), __DESKTOP__: JSON.stringify(!!process.env.TAURI_ENV_PLATFORM) },
  clearScreen: false,
  server: { port: 1420, strictPort: true, host: process.env.TAURI_DEV_HOST || '127.0.0.1' },
  build: { target: 'es2022', modulePreload: { polyfill: false }, chunkSizeWarningLimit: 900 },
})
