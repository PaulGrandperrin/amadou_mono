import 'package:amadou/providers/authed_client.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:logging/logging.dart';

import '../router.dart';

final log = Logger('App');

class App extends ConsumerWidget {
  const App({super.key});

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
      data: (data) => _AmadouMaterialApp(isLoggedIn: data != null),
      error: (error, stack) => Error.throwWithStackTrace(error, stack),
    );
  }
}

class _AmadouMaterialApp extends HookWidget {
  // Keyed on auth state so flipping isLoggedIn unmounts child Router listeners
  // before useEffect disposes the previous GoRouter.
  _AmadouMaterialApp({required this.isLoggedIn})
    : super(key: ValueKey(isLoggedIn));

  final bool isLoggedIn;

  @override
  Widget build(BuildContext context) {
    final router = useMemoized(
      () => isLoggedIn ? buildRouterLoggedIn() : buildRouterLoggedOut(),
    );
    useEffect(() => router.dispose, [router]);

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
