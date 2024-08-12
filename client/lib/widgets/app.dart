
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../pages/conversation.dart';
import '../pages/home.dart';
import 'eager_init.dart';

class App extends StatelessWidget {
  const App({super.key});

  @override
  Widget build(BuildContext context) {

    final _router = GoRouter(
      routes: [
        GoRoute(
          path: '/',
          builder: (context, state) => const EagerInit(
            child: HomePage(title: 'Amadou ❤️‍🔥'),
          ),
          routes: [
            GoRoute(
              path: 'conversation/:userId',
              builder: (context, state) => ConversationPage(userId: state.pathParameters['userId']!),
            )
          ],
        ),
      ],
    );

    return MaterialApp.router(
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
      routerConfig: _router,
    );
  }
}