import { build } from 'vite';
import { resolve } from 'node:path';

// Exercise the real dashboard with catalogue job IDs. Only the wait reason for
// these CPU jobs is substituted, because YuNet does not currently run on GPU.
const [project, destination] = process.argv.slice(2);
await build({
  root: resolve(project),
  build: { outDir: resolve(destination), emptyOutDir: false },
  plugins: [{
    name: 'qualification-mesure-gpu',
    enforce: 'pre',
    resolveId(source, importer) {
      if (source === '@tauri-apps/api/core' && importer?.endsWith('/IndexingDashboard.tsx')) {
        return '\0qualification-gpu';
      }
    },
    load(id) {
      if (id !== '\0qualification-gpu') return;
      return `
        import { invoke as nativeInvoke } from '@tauri-apps/api/core';
        export async function invoke(command, args) {
          const value = await nativeInvoke(command, args);
          if (['face_schedule_wait', 'dispatched_job_wait'].includes(command) && value?.reason === 'user_activity') {
            return { ...value, reason: 'load_unavailable', resource: 'GPU' };
          }
          return value;
        }`;
    },
  }],
});
