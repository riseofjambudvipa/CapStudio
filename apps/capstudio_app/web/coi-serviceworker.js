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

    event.respondWith(
      fetch(request)
        .then((response) => {
          if (response.status === 0) {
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
        registration.addEventListener('updatefound', () => {
          window.location.reload();
        });
        if (registration.active && !navigator.serviceWorker.controller) {
          window.location.reload();
        }
      })
      .catch(() => {
        // Static host without service-worker privileges falls back gracefully.
      });
  })();
}
