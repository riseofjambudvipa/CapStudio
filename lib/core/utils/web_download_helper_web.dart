// lib/core/utils/web_download_helper_web.dart
import 'dart:async';
import 'dart:convert';
import 'dart:js_interop';
import 'dart:typed_data';
import 'package:web/web.dart' as web;

void downloadFileWeb(String content, String fileName) {
  final bytes = utf8.encode(content);
  final blob = web.Blob([bytes.toJS].toJS);
  final url = web.URL.createObjectURL(blob);
  final anchor = web.document.createElement('a') as web.HTMLAnchorElement;
  anchor.href = url;
  anchor.download = fileName;
  anchor.click();
  // Defer revoking the object URL to allow the browser to initiate download.
  Timer(const Duration(seconds: 30), () {
    web.URL.revokeObjectURL(url);
  });
}

void downloadBytesWeb(Uint8List bytes, String fileName, [String mimeType = 'application/octet-stream']) {
  final blob = web.Blob([bytes.toJS].toJS, web.BlobPropertyBag(type: mimeType));
  final url = web.URL.createObjectURL(blob);
  final anchor = web.document.createElement('a') as web.HTMLAnchorElement;
  anchor.href = url;
  anchor.download = fileName;
  anchor.click();
  Timer(const Duration(seconds: 30), () {
    web.URL.revokeObjectURL(url);
  });
}
