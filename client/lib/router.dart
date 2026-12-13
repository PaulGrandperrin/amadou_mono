import 'package:amadou/pages/login.dart';
import 'package:amadou/pages/signup.dart';
import 'package:amadou/pages/update_credentials.dart';
import 'package:amadou/widgets/animated_navigator_container.dart';
import 'package:material_ui/material_ui.dart';
import 'package:go_router/go_router.dart';

import 'pages/conversation.dart';
import 'pages/home.dart';
import 'widgets/conversation_list.dart';
import 'widgets/eager_init.dart';
import 'widgets/search.dart';
import 'widgets/settings.dart';

// final _rootNavigatorKey = GlobalKey<NavigatorState>(debugLabel: 'root');

GoRouter buildRouterLoggedOut() => GoRouter(
  // alternatives are auto_route and beamer
  onException: (context, state, router) =>
      router.go('/login'), // TODO show error page ?
  // navigatorKey: _rootNavigatorKey,
  initialLocation: '/login',
  debugLogDiagnostics: true,
  routes: [
    GoRoute(
      path: '/login',
      pageBuilder: (context, state) => const MaterialPage(child: Login()),
    ),
    GoRoute(
      path: '/signup',
      pageBuilder: (context, state) => const MaterialPage(child: SignUp()),
    ),
  ],
);

GoRouter buildRouterLoggedIn() => GoRouter(
  // alternatives are auto_route and beamer
  onException: (context, state, router) =>
      router.go('/search'), // TODO show error page ?
  // navigatorKey: _rootNavigatorKey,
  initialLocation: '/search',
  debugLogDiagnostics: true,
  routes: [
    StatefulShellRoute(
      navigatorContainerBuilder: (context, navigationShell, children) {
        return AnimatedNavigatorContainer(
          currentIndex: navigationShell.currentIndex,
          duration: const Duration(milliseconds: 150),
          children: children,
        );
      },
      pageBuilder: (context, state, navigationShell) => MaterialPage(
        child: EagerInit(child: HomePage(navigationShell: navigationShell)),
      ),
      branches: [
        StatefulShellBranch(
          routes: [
            GoRoute(
              path: '/search',
              pageBuilder: (constext, state) =>
                  const MaterialPage(child: SearchWidget()),
            ),
          ],
        ),
        StatefulShellBranch(
          routes: [
            GoRoute(
              path: '/conversation',
              pageBuilder: (context, state) =>
                  const MaterialPage(child: ConversationListWidget()),
              routes: [
                GoRoute(
                  path: ':userId',
                  // parentNavigatorKey: _rootNavigatorKey,
                  pageBuilder: (context, state) => MaterialPage(
                    child: ConversationPage(
                      userId: state.pathParameters['userId']!,
                    ),
                  ),
                ),
              ],
            ),
          ],
        ),
        StatefulShellBranch(
          routes: [
            GoRoute(
              path: '/settings',
              pageBuilder: (context, state) =>
                  const MaterialPage(child: SettingsWidget()),
              routes: [
                GoRoute(
                  path: 'update_credentials',
                  // parentNavigatorKey: _rootNavigatorKey,
                  pageBuilder: (context, state) =>
                      const MaterialPage(child: UpdateCredentialsPage()),
                ),
              ],
            ),
          ],
        ),
      ],
    ),
  ],
);
