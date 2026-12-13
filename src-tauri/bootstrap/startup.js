async function checkEngine() {
  const status = document.getElementById('status');
  const request = { version: 1, id: 'startup', params: {} };

  try {
    const response = await window.__TAURI__.core.invoke('health_check', { request });
    if (response.version === request.version && response.id === request.id && response.result?.status === 'ready') {
      status.textContent = 'Le moteur local répond.';
      return;
    }
  } catch {
    // Expose a stable message rather than the underlying IPC error.
  }
  status.textContent = 'Le moteur local est indisponible.';
}

checkEngine();
