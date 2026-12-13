import 'package:amadou/providers/authed_client.dart';
import 'package:amadou/widgets/frosted_glass.dart';
import 'package:material_ui/material_ui.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

class HomePage extends HookConsumerWidget {
  static const double cornerRadius = 30;
  final StatefulNavigationShell navigationShell;

  const HomePage({super.key, required this.navigationShell});

  static const titles = ['Search', 'Conversations', 'Settings'];

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return Scaffold(
      extendBodyBehindAppBar: true,
      extendBody: true,
      resizeToAvoidBottomInset: false,
      appBar: AppBar(
        title: Text(titles[navigationShell.currentIndex]),
        backgroundColor: Colors.transparent,
        scrolledUnderElevation: 0, // prevents the app bar from changing color when scrolling under it
      ),
      body: Builder(
        builder: (context) {
          // builder needed to get the padding from context
          const edgeHackWidth =
              2.0; // 1 / MediaQuery.of(context).devicePixelRatio;
          return Stack(
            children: [
              navigationShell,
              IgnorePointer(
                child: Column(
                  // HACK: fix to avoid visual glitch when using blur: https://github.com/flutter/flutter/issues/110318
                  // TODO: also add vertical lines on the sides of the top and bottom bars
                  // TODO: eventually find a way to render the body beyond the screen edges
                  children: [
                    Container(
                      height: 12 + MediaQuery.paddingOf(context).top,
                      decoration: const BoxDecoration(
                        border: Border(
                          top: BorderSide(
                            width: edgeHackWidth,
                            color: Colors.white,
                          ), // TODO use theme
                          left: BorderSide(
                            width: edgeHackWidth,
                            color: Colors.white,
                          ), // TODO use theme
                          right: BorderSide(
                            width: edgeHackWidth,
                            color: Colors.white,
                          ), // TODO use theme
                        ),
                      ),
                    ),
                    const Expanded(child: SizedBox.shrink()),
                    Container(
                      height: 12 + MediaQuery.paddingOf(context).bottom,
                      decoration: const BoxDecoration(
                        border: Border(
                          left: BorderSide(
                            width: edgeHackWidth,
                            color: Colors.white,
                          ), // TODO use theme
                          right: BorderSide(
                            width: edgeHackWidth,
                            color: Colors.white,
                          ), // TODO use theme
                          bottom: BorderSide(
                            width: edgeHackWidth,
                            color: Colors.white,
                          ), // TODO use theme
                        ),
                      ),
                    ),
                  ],
                ),
              ),
              IgnorePointer(
                child: Column(
                  children: [
                    SizedBox(
                      height: cornerRadius + MediaQuery.paddingOf(context).top,
                      child: const FrostedGlassRoundedDown(
                        radius: cornerRadius,
                      ),
                    ),
                    const Expanded(child: SizedBox.shrink()),
                    SizedBox(
                      height:
                          cornerRadius + MediaQuery.paddingOf(context).bottom,
                      child: const FrostedGlassRoundedUp(radius: cornerRadius),
                    ),
                  ],
                ),
              ),
            ],
          );
        },
      ),
      floatingActionButton: FloatingActionButton(
        onPressed: () async {
          await ref.read(authedClientProvider.notifier).logout();
        },
        tooltip: 'Logout',
        child: const Icon(Icons.logout),
      ),
      bottomNavigationBar: NavigationBar(
        backgroundColor: Colors.transparent,
        selectedIndex: navigationShell.currentIndex,
        onDestinationSelected: (int index) => navigationShell.goBranch(
          index,
          initialLocation: index == navigationShell.currentIndex,
        ),
        labelBehavior: NavigationDestinationLabelBehavior.onlyShowSelected,
        destinations: const <NavigationDestination>[
          NavigationDestination(icon: Icon(Icons.search), label: 'Search'),
          NavigationDestination(icon: Icon(Icons.chat), label: 'Conversations'),
          NavigationDestination(icon: Icon(Icons.settings), label: 'Settings'),
        ],
      ),
    );
  }
}
