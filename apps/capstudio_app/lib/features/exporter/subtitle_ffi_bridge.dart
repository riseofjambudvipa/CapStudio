// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

export 'subtitle_ffi_bridge_native.dart'
    if (dart.library.js_interop) 'subtitle_ffi_bridge_web.dart';
