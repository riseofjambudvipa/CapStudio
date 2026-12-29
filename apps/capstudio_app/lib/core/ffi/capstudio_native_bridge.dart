// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

export 'capstudio_native_bridge_native.dart'
    if (dart.library.js_interop) 'capstudio_native_bridge_web.dart';
