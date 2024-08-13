
import 'package:amadou/widgets/conversation_list.dart';
import 'package:amadou/widgets/search.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

import '../pages/conversation.dart';
import '../pages/home.dart';
import 'eager_init.dart';
import 'settings.dart';

final _rootNavigatorKey = GlobalKey<NavigatorState>(debugLabel: 'root');

class App extends StatelessWidget {
  App({super.key});

  final _router = GoRouter(
    onException: (context, state, router) => router.go('/search'), // TODO show error page ?
    navigatorKey: _rootNavigatorKey,
    initialLocation: '/search',
    debugLogDiagnostics: true,
    routes: [
      StatefulShellRoute.indexedStack(
        builder: (context, state, navigationShell) => EagerInit(
          child: HomePage(title: 'Amadou ❤️‍🔥', navigationShell: navigationShell),
        ),
        branches: [
          StatefulShellBranch(
            routes: [
              GoRoute(
                path: '/search',
                builder: (context, state) => const SearchWidget(),
              ),
            ]
          ),
          StatefulShellBranch(
            routes: [
              GoRoute(
                path: '/conversation',
                builder: (context, state) => const ConversationListWidget(),
                routes: [
                  GoRoute(
                    path: ':userId',
                    parentNavigatorKey: _rootNavigatorKey,
                    builder: (context, state) => ConversationPage(userId: state.pathParameters['userId']!),
                  ),
                ],
              ),
            ]
          ),
          StatefulShellBranch(
            routes: [
              GoRoute(
                path: '/settings',
                builder: (context, state) => const SettingsWidget(),
              ),
            ]
          ),
        ],
      ),
    ],
  );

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
            // Set the predictive back transitions for Android.
            // TargetPlatform.android: PredictiveBackPageTransitionsBuilder(),
          },
        ),
      ),
      routerConfig: _router,
    );
  }
}