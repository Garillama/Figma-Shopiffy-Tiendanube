import { listen } from '@tauri-apps/api/event';

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

/**
 * Escucha un evento de Tauri solo si la app corre dentro del runtime Tauri.
 * En pruebas o en el navegador devuelve un unlisten no-op.
 */
export async function listenTauriEvent<T>(
  event: string,
  handler: (event: { payload: T }) => void
): Promise<() => void> {
  if (typeof window === 'undefined' || !window.__TAURI_INTERNALS__) {
    return () => undefined;
  }
  try {
    return await listen<T>(event, handler);
  } catch {
    return () => undefined;
  }
}
