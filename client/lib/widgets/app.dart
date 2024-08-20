import 'package:flutter/material.dart';
import '../custom/my_page_transition.dart';
import '../router.dart';

class App extends StatelessWidget {
  const App({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp.router(
      title: 'Amadou',
      theme: ThemeData(
        colorScheme: const ColorScheme.light(
          primary: Color.fromARGB(255, 153, 17, 184),
          secondary: Color.fromARGB(255, 7, 202, 108),
        ),
        useMaterial3: true,
        pageTransitionsTheme: const PageTransitionsTheme(
          builders: <TargetPlatform, PageTransitionsBuilder>{
            // TargetPlatform.android: PredictiveBackPageTransitionsBuilder(),
            // TargetPlatform.android: MyPageTransition(),
            TargetPlatform.android: FadeUpwardsPageTransitionsBuilder(),
          },
        ),
      ),
      routerConfig: router,
    );
  }
}