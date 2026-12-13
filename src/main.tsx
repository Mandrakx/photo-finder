import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { ActionButton } from './components/ActionButton';
import { StatusMessage } from './components/StatusMessage';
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

const statusTones = {
  starting: 'pending',
  ready: 'ready',
  unavailable: 'error',
} as const;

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
    <main className="mx-auto flex min-h-screen max-w-3xl flex-col justify-center gap-5 px-4 py-12 sm:px-8">
      <h1 className="text-4xl font-semibold tracking-tight text-slate-50">Photo Finder</h1>
      <StatusMessage id="engine-status" tone={statusTones[state]}>{messages[state]}</StatusMessage>
      <ActionButton
        className="self-start"
        aria-describedby="engine-status"
        busy={state === 'starting'}
        onClick={refreshEngine}
      >
        {state === 'unavailable' ? 'Réessayer' : 'Vérifier le moteur'}
      </ActionButton>
    </main>
  );
}

const root = document.getElementById('root');
if (!root) throw new Error('Missing application root.');

createRoot(root).render(<App />);
