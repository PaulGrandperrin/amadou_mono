import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import 'widgets/app.dart';

void main() {
  if (kDebugMode) {
    // debugDefaultTargetPlatformOverride = TargetPlatform.iOS;
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
  }
  runApp(
    ProviderScope(
      child: App()
    )
  );
}
