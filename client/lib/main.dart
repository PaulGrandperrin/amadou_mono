import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:flutter_web_plugins/url_strategy.dart';
import 'package:logging/logging.dart';

import 'widgets/app.dart';

void main() {

  // Logger.root.clearListeners();
  // Logger.root.onRecord.listen((record) {
  //   debugPrint('[${record.level.name}] ${record.time} [${record.loggerName}] ${record.message}');
  // });

  if (kDebugMode) {
    Logger.root.level = Level.ALL;
    // debugDefaultTargetPlatformOverride = TargetPlatform.iOS;
    debugDefaultTargetPlatformOverride = TargetPlatform.android;
  } else {
    Logger.root.level = Level.OFF;
  }

  usePathUrlStrategy();

  runApp(
    const ProviderScope(
      child: App()
    )
  );
}
