import 'package:amadou/providers/authed_client.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:logging/logging.dart';
import '../router.dart';

final log = Logger('App');

class App extends HookConsumerWidget {
  const App({super.key});

  Widget buildApp(GoRouter router) => MaterialApp.router(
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

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final authedClient = ref.watch(authedClientProvider);
    log.info("Authentication status: $authedClient");
    return authedClient.when(
        loading: () => const Center(
          child: SizedBox(
            width: 50,
            height: 50,
            child: CircularProgressIndicator(),
          ),
        ),
        data: (data) {
          final router = data == null ? buildRouterLoggedOut() : buildRouterLoggedIn();
          return buildApp(router);
        },
        error: (error, stack) => Error.throwWithStackTrace(error, stack),
      );
  }
}