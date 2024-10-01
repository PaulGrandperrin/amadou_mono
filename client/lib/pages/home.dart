import 'package:amadou/providers/conversations.dart';
import 'package:amadou/providers/db.dart';
import 'package:amadou/widgets/animated_text.dart';
import 'package:amadou/widgets/frosted_glass.dart';
import 'package:amadou/widgets/media_query_padding.dart';
import 'package:flutter/material.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../models/conversation.dart';
import '../services/drift.dart' as drift;

class HomePage extends HookConsumerWidget {
  static const double cornerRadius = 30;
  final StatefulNavigationShell navigationShell;
  
  const HomePage({super.key, required this.navigationShell});

  static const titles = ['Search', 'Conversations', 'Settings'];

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final counter = useState(200);
    return Scaffold(
      extendBodyBehindAppBar: true,
      extendBody: true,
      resizeToAvoidBottomInset: false,
      appBar: AppBar(
        title: Text(titles[navigationShell.currentIndex]),
        backgroundColor: Colors.transparent,
        scrolledUnderElevation: 0, // prevents the app bar from changing color when scrolling under it
      ),
      body: Builder(builder: (context) { // builder needed to get the padding from context
          const edgeHackWidth = 2.0; // 1 / MediaQuery.of(context).devicePixelRatio;
          return Stack(
            children: [
              navigationShell,
              Column( // HACK: fix to avoid visual glitch when using blur: https://github.com/flutter/flutter/issues/110318
                // TODO: also add vertical lines on the sides of the top and bottom bars
                // TODO: eventually find a way to render the body beyond the screen edges
                children: [
                  Container(height: 12 + MediaQuery.paddingOf(context).top, decoration: const BoxDecoration(
                    border: Border(
                      top:   BorderSide(width: edgeHackWidth, color: Colors.white), // TODO use theme
                      left:  BorderSide(width: edgeHackWidth, color: Colors.white), // TODO use theme
                      right: BorderSide(width: edgeHackWidth, color: Colors.white), // TODO use theme
                    )
                  )),
                  const Expanded(child: SizedBox.shrink()),
                  Container(height: 12 - cornerRadius + MediaQuery.paddingOf(context).bottom, decoration: const BoxDecoration(
                    border: Border(
                      left:   BorderSide(width: edgeHackWidth, color: Colors.white), // TODO use theme
                      right:  BorderSide(width: edgeHackWidth, color: Colors.white), // TODO use theme
                      bottom: BorderSide(width: edgeHackWidth, color: Colors.white), // TODO use theme
                    )
                  )),
                ],
              ),
              IgnorePointer(
                child: Column(
                  children: [
                    SizedBox(
                      height: cornerRadius + MediaQuery.paddingOf(context).top,
                      child: const FrostedGlassRoundedDown(radius: cornerRadius),
                    ),
                    const Expanded(child: SizedBox.shrink()),
                    SizedBox(
                      height: MediaQuery.paddingOf(context).bottom,
                      child: const FrostedGlassRoundedUp(radius: cornerRadius),
                    ),
                  ],
                ),
              ),
            ],
          );
        }
      ),
      floatingActionButton: FloatingActionButton(
        onPressed: () async {
          // ref.read(counterProvider('a').notifier).increment();
          counter.value = counter.value + 1;
          await ref.read(dbProvider).addUser(drift.User(id: "${counter.value}", name: 'Jane Doe ${counter.value}'));
          await ref.read(conversationsProvider.notifier).add(Conversation(userId: "${counter.value}", messages: []));
        },
        tooltip: 'Increment',
        child: const Icon(Icons.add),
      ),
      bottomNavigationBar: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          const SizedBox(height: cornerRadius),
          NavigationBar(
            backgroundColor: Colors.transparent,
            selectedIndex: navigationShell.currentIndex,
            onDestinationSelected: (int index) => navigationShell.goBranch(index, initialLocation: index == navigationShell.currentIndex),
            labelBehavior: NavigationDestinationLabelBehavior.onlyShowSelected,
            destinations: const <NavigationDestination>[
              NavigationDestination(
                icon: Icon(Icons.search),
                label: 'Search',
              ),
              NavigationDestination(
                icon: Icon(Icons.chat),
                label: 'Conversations',
              ),
              NavigationDestination(
                icon: Icon(Icons.settings),
                label: 'Settings',
              ),
            ],
          ),
        ],
      ),
    );
  }
}