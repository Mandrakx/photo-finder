import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { useEffect, useMemo, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { ActionButton } from './components/ActionButton';
import { IndexingDashboard } from './components/IndexingDashboard';
import { LibraryNavigation } from './components/LibraryNavigation';
import { indexFormats, SourceSettings, type IndexFormat } from './components/SourceSettings';
import { StatusMessage } from './components/StatusMessage';
import type { SearchTransport } from './library-search';
import { createIndexingMonitor, type IndexingTransport, type IndexingView } from './indexing-monitor';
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

const searchPhotos: SearchTransport = (request) => invoke('search', { request });
const indexingTransport: IndexingTransport = {
  subscribe: (receive) => listen<unknown>('indexing_progress', ({ payload }) => receive(payload)),
  request: (command, request) => invoke(command, { request }),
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
  const [formats, setFormats] = useState<readonly IndexFormat[]>(indexFormats);
  const [indexing, setIndexing] = useState<IndexingView>({
    jobs: [], pending: [], failures: [], connectionFailed: false,
  });
  const monitor = useMemo(() => createIndexingMonitor(indexingTransport, setIndexing), []);

  useEffect(() => {
    void checkEngine().then(setState);
  }, []);

  useEffect(() => {
    function connect() { void monitor.connect(); }
    connect();
    window.addEventListener('online', connect);
    return () => {
      window.removeEventListener('online', connect);
      monitor.disconnect();
    };
  }, [monitor]);

  async function refreshEngine() {
    setState('starting');
    setState(await checkEngine());
  }

  function toggleFormat(format: IndexFormat) {
    setFormats((current) => current.includes(format)
      ? current.filter((entry) => entry !== format)
      : [...current, format]);
  }

  return (
    <LibraryNavigation
      searchPhotos={searchPhotos}
      indexing={<IndexingDashboard view={indexing} onControl={monitor.control} onReconnect={monitor.connect} />}
      settings={(
      <div className="grid gap-8">
        <SourceSettings engineReady={state === 'ready'} selectedFormats={formats} onToggleFormat={toggleFormat} />
        <div className="grid max-w-xl gap-3 justify-items-start">
          <StatusMessage id="engine-status" tone={statusTones[state]}>{messages[state]}</StatusMessage>
          <ActionButton
            aria-describedby="engine-status"
            busy={state === 'starting'}
            onClick={refreshEngine}
          >
            {state === 'unavailable' ? 'Réessayer' : 'Vérifier le moteur'}
          </ActionButton>
        </div>
      </div>
    )} />
  );
}

const root = document.getElementById('root');
if (!root) throw new Error('Missing application root.');

createRoot(root).render(<App />);
