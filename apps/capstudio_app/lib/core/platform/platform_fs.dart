// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 CapStudio Contributors

export 'platform_fs_io.dart'
    if (dart.library.js_interop) 'platform_fs_web.dart';
