import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:flutter_web_plugins/url_strategy.dart';
import 'package:logging/logging.dart';
import 'package:amadou/rust_ffi/frb_generated.dart';

import 'widgets/app.dart';

Future<void> main() async {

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

  await RustLib.init();

  usePathUrlStrategy();

  WidgetsFlutterBinding.ensureInitialized();

  // SystemChrome.setSystemUIOverlayStyle(
  //   const SystemUiOverlayStyle(
  //     statusBarColor: Colors.transparent, // extremely short lived effect on Android 15, reverts to transparent
  //     statusBarIconBrightness: Brightness.light, // extremely short lived effect on Android 15, reverts to light
  //     statusBarBrightness: Brightness.dark, // no effects on Android 15
  //     systemStatusBarContrastEnforced: false,

  //     systemNavigationBarColor: Colors.transparent,
  //     systemNavigationBarIconBrightness: Brightness.light, // no effects on Android 15
  //     systemNavigationBarDividerColor: Colors.red, // no effects on Android 15
  //     systemNavigationBarContrastEnforced: false,
  //   ),
  // );

  // SystemChrome.setEnabledSystemUIMode(SystemUiMode.edgeToEdge);

  runApp(
    const ProviderScope(
      child: App()
    )
  );
}
