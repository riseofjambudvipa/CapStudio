// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors
//
// Cross-Origin Isolation (COOP/COEP) Service Worker fallback for static hosts
// (e.g. GitHub Pages) that cannot emit custom HTTP response headers needed for
// WASM SharedArrayBuffer and OPFS workers.

if (typeof window === 'undefined') {
  self.addEventListener('install', () => {
    self.skipWaiting();
  });

  self.addEventListener('activate', (event) => {
    event.waitUntil(self.clients.claim());
  });

  self.addEventListener('fetch', (event) => {
    const request = event.request;
    if (request.cache === 'only-if-cached' && request.mode !== 'same-origin') {
      return;
    }
    try {
      if (new URL(request.url).origin !== self.location.origin) {
        return;
      }
    } catch (_) {
      return;
    }

    event.respondWith(
      fetch(request)
        .then((response) => {
          if (
            response.status === 0 ||
            response.status === 101 ||
            response.status === 204 ||
            response.status === 205 ||
            response.status === 304
          ) {
            return response;
          }
          const headers = new Headers(response.headers);
          headers.set('Cross-Origin-Embedder-Policy', 'require-corp');
          headers.set('Cross-Origin-Opener-Policy', 'same-origin');
          headers.set('Cross-Origin-Resource-Policy', 'same-origin');
          return new Response(response.body, {
            status: response.status,
            statusText: response.statusText,
            headers,
          });
        })
        .catch((err) => Promise.reject(err)),
    );
  });
} else {
  (() => {
    if (window.crossOriginIsolated || !('serviceWorker' in navigator)) {
      return;
    }
    const script = document.currentScript;
    const swUrl = (script && script.src) || 'coi-serviceworker.js';
    navigator.serviceWorker
      .register(swUrl)
      .then((registration) => {
        const reloadOnce = () => {
          try {
            if (window.sessionStorage.getItem('capstudio_coi_reloaded') === '1') return;
            window.sessionStorage.setItem('capstudio_coi_reloaded', '1');
          } catch (_) {
            return;
          }
          window.location.reload();
        };
        navigator.serviceWorker.addEventListener('controllerchange', reloadOnce);
        registration.addEventListener('updatefound', () => {
          const installing = registration.installing;
          if (!installing) return;
          installing.addEventListener('statechange', () => {
            if (installing.state === 'activated') reloadOnce();
          });
        });
        if (registration.active && !navigator.serviceWorker.controller) {
          reloadOnce();
        }
      })
      .catch(() => {
        // Static host without service-worker privileges falls back gracefully.
      });
  })();
}
