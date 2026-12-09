// lib/core/utils/web_download_helper_stub.dart
import 'dart:typed_data';

void downloadFileWeb(String content, String fileName) {
  // No-op on native platforms
}

void downloadBytesWeb(Uint8List bytes, String fileName, [String mimeType = 'application/octet-stream']) {
  // No-op on native platforms
}
