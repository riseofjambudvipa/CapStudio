#!/usr/bin/env python3
# Copyright (c) 2026 CapStudio Contributors
# Licensed under the GNU General Public License v3.0 (GPL-3.0-only).
# See LICENSE in the repository root for details.

import http.server
import os
import sys

# Ensure UTF-8 output encoding
if hasattr(sys.stdout, 'reconfigure'):
    try:
        sys.stdout.reconfigure(encoding='utf-8')
    except Exception:
        pass

DEFAULT_PORT = 8080

script_dir = os.path.dirname(os.path.abspath(__file__))
current = script_dir
project_root = None
while current and os.path.dirname(current) != current:
    if os.path.exists(os.path.join(current, 'pubspec.yaml')):
        project_root = current
        break
    current = os.path.dirname(current)
if not project_root:
    project_root = os.path.abspath(os.path.join(script_dir, '..', '..', '..'))

DIRECTORY = os.path.abspath(os.path.join(project_root, 'build', 'web'))

class DualHeaderHandler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=DIRECTORY, **kwargs)

    def end_headers(self):
        self.send_header('Cross-Origin-Opener-Policy', 'same-origin')
        self.send_header('Cross-Origin-Embedder-Policy', 'require-corp')
        self.send_header('Access-Control-Allow-Origin', '*')
        self.send_header('Cache-Control', 'no-cache')
        super().end_headers()

    def guess_type(self, path):
        if path.endswith('.wasm'):
            return 'application/wasm'
        if path.endswith('.js') or path.endswith('.mjs'):
            return 'text/javascript'
        return super().guess_type(path)

    def translate_path(self, path):
        resolved = super().translate_path(path)
        if not os.path.exists(resolved):
            # Flutter Web assets can be referenced as /assets/xyz or /assets/assets/xyz
            if '/assets/' in path and '/assets/assets/' not in path:
                alt_path = path.replace('/assets/', '/assets/assets/', 1)
                alt_resolved = super().translate_path(alt_path)
                if os.path.exists(alt_resolved):
                    return alt_resolved
        return resolved

    def do_POST(self):
        if self.path == '/save_snapshot':
            content_length = int(self.headers.get('Content-Length', 0))
            if content_length <= 0 or content_length > 50 * 1024 * 1024:
                self.send_response(400)
                self.end_headers()
                return
            try:
                body = self.rfile.read(content_length).decode('utf-8')
                if ',' in body:
                    body = body.split(',', 1)[1]
                import base64
                img_bytes = base64.b64decode(body)
                out_path = os.environ.get('SNAPSHOT_PATH', os.path.join(os.path.dirname(os.path.abspath(__file__)), 'editor_live_snapshot.png'))
                with open(out_path, 'wb') as f:
                    f.write(img_bytes)
                self.send_response(200)
                self.send_header('Content-Type', 'text/plain')
                self.send_header('Access-Control-Allow-Origin', '*')
                self.end_headers()
                self.wfile.write(f'Saved {len(img_bytes)} bytes'.encode('utf-8'))
            except Exception as e:
                self.send_response(500)
                self.end_headers()
            return
        self.send_response(404)
        self.end_headers()

    def log_message(self, format, *args):
        try:
            message = format % args if args else format
        except Exception:
            message = ' '.join(str(a) for a in args) if args else format
        sys.stdout.write(f"[{self.log_date_time_string()}] {message}\n")
        sys.stdout.flush()

def find_available_port(start_port=8080, max_attempts=10):
    import socket
    for p in range(start_port, start_port + max_attempts):
        with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
            if s.connect_ex(('127.0.0.1', p)) != 0:
                return p
    return start_port

if __name__ == '__main__':
    if "-h" in sys.argv or "--help" in sys.argv:
        print("Usage: python third_party/scripts/web/serve_web.py [PORT]")
        print("")
        print("Starts a local HTTP development server with COOP/COEP headers")
        print("for CapStudio WebAssembly and SharedArrayBuffer testing.")
        print(f"Default port: {DEFAULT_PORT} (or next available free port)")
        sys.exit(0)

    if not os.path.exists(DIRECTORY):
        print(f"WARNING: Web build directory does not exist yet: {DIRECTORY}")
        print("Run 'flutter build web' to compile the web application before serving.")
        print("")

    port = DEFAULT_PORT
    if len(sys.argv) > 1:
        try:
            port = int(sys.argv[1])
        except ValueError:
            print(f"ERROR: Invalid port '{sys.argv[1]}'. Expected an integer.", file=sys.stderr)
            sys.exit(1)
    else:
        port = find_available_port(DEFAULT_PORT)

    server_address = ("127.0.0.1", port)
    
    # Threading server allows handling multiple browser asset requests simultaneously
    httpd = http.server.ThreadingHTTPServer(server_address, DualHeaderHandler)
    httpd.daemon_threads = True
    print(f"CapStudio Web Dev Server running at http://127.0.0.1:{port}")
    print(f"Serving directory: {DIRECTORY}")
    print("COOP/COEP headers enabled for full WebAssembly and SharedArrayBuffer testing.")
    sys.stdout.flush()
    try:
        httpd.serve_forever()
    except KeyboardInterrupt:
        print("\nShutting down server.")
        httpd.server_close()
