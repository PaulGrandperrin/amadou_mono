
import 'package:flutter/material.dart';

import '../pages/home.dart';
import 'eager_init.dart';

class App extends StatelessWidget {
  const App({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Amadou',
      theme: ThemeData(
        colorScheme: const ColorScheme.light(
          primary: Colors.redAccent,
          secondary: Colors.orangeAccent,
        ),
        useMaterial3: true,
        pageTransitionsTheme: const PageTransitionsTheme(
          builders: <TargetPlatform, PageTransitionsBuilder>{
            // Set the predictive back transitions for Android.
            // TargetPlatform.android: PredictiveBackPageTransitionsBuilder(),
          },
        ),
      ),
      home: const EagerInit(
        child: HomePage(title: 'Amadou ❤️‍🔥'),
      ),
    );
  }
}