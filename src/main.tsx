import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import './index.css';

type EngineState = 'starting' | 'ready' | 'unavailable';

type HealthResponse = {
  version: 1;
  id: string;
} & ({ result: { status: 'ready' } } | { error: { code: string } });

const messages: Record<EngineState, string> = {
  starting: 'Démarrage du moteur local…',
  ready: 'Le moteur local répond.',
  unavailable: 'Le moteur local est indisponible.',
};

async function checkEngine(): Promise<EngineState> {
  const request = { version: 1, id: 'startup', params: {} };

  try {
    const response = await invoke<HealthResponse>('health_check', { request });
    if (
      response.version === request.version && response.id === request.id &&
      'result' in response && response.result.status === 'ready'
    ) {
      return 'ready';
    }
  } catch {
    // Keep diagnostics from the IPC channel out of the interface.
  }
  return 'unavailable';
}

function App() {
  const [state, setState] = useState<EngineState>('starting');

  useEffect(() => {
    void checkEngine().then(setState);
  }, []);

  async function refreshEngine() {
    setState('starting');
    setState(await checkEngine());
  }

  return (
    <main className="mx-auto flex min-h-screen max-w-3xl flex-col justify-center px-8 py-12">
      <h1 className="text-4xl font-semibold tracking-tight text-slate-50">Photo Finder</h1>
      <p role="status" className="mt-4 text-base text-slate-300">{messages[state]}</p>
      {state === 'unavailable' && (
        <button
          className="mt-6 self-start rounded-md border border-slate-500 px-4 py-2 text-sm font-medium hover:bg-slate-800 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-sky-400"
          type="button"
          onClick={refreshEngine}
        >
          Réessayer
        </button>
      )}
    </main>
  );
}

const root = document.getElementById('root');
if (!root) throw new Error('Missing application root.');

createRoot(root).render(<App />);
