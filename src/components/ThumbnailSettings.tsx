import { invoke } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { ActionButton } from './ActionButton';
import { StatusMessage } from './StatusMessage';

type CacheStats = { entries: number; used_bytes: number; limit_mib: number; write_failed: boolean };
const format = new Intl.NumberFormat('fr', { maximumFractionDigits: 2 });

export function ThumbnailSettings() {
  const [stats, setStats] = useState<CacheStats>();
  const [quota, setQuota] = useState('');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState(false);

  useEffect(() => {
    let active = true;
    void invoke<CacheStats>('thumbnail_cache', { limitMib: null }).then((result) => {
      if (active) {
        setStats(result);
        setQuota(String(result.limit_mib));
      }
    }, () => { if (active) setError(true); });
    return () => { active = false; };
  }, []);

  async function save() {
    setBusy(true);
    try {
      const result = await invoke<CacheStats>('thumbnail_cache', { limitMib: Number(quota) });
      setStats(result);
      setQuota(String(result.limit_mib));
      setError(false);
    } catch { setError(true); }
    finally { setBusy(false); }
  }

  return (
    <section className="settings-card grid gap-3" aria-labelledby="thumbnail-settings-title">
      <h3 id="thumbnail-settings-title" className="font-semibold">Miniatures sur ce PC</h3>
      {stats && <>
        <p role="status">{format.format(stats.entries)} miniature{stats.entries > 1 ? 's' : ''} · {format.format(stats.used_bytes / 1048576)} Mio sur {format.format(stats.limit_mib)} Mio</p>
        <p className="library-muted">Quand la limite est atteinte, Photo Finder retire les miniatures les moins récemment consultées. Vos photos restent intactes.</p>
        <form className="flex flex-wrap items-center gap-3" onSubmit={(event) => {
          event.preventDefault();
          if (!busy) void save();
        }}>
          <label className="flex flex-wrap items-center gap-2">Limite en Mio
            <input className="library-field w-28 max-w-full" type="number" min={1} max={16384} required
              value={quota} disabled={busy} onChange={(event) => setQuota(event.target.value)} />
          </label>
          <ActionButton type="submit" busy={busy}>Appliquer</ActionButton>
        </form>
      </>}
      {error && <StatusMessage tone="error">Accès au cache impossible. Le rendu en mémoire reste disponible.</StatusMessage>}
      {stats?.write_failed && <StatusMessage tone="error">Enregistrement des miniatures interrompu. Vérifiez l’espace disque disponible.</StatusMessage>}
    </section>
  );
}
