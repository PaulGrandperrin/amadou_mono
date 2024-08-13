import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../providers/counter.dart';

class HomePage extends HookConsumerWidget {
  final Widget child;
  
  const HomePage({super.key, required this.title, required this.child});

  final String title;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return Scaffold(
      appBar: AppBar(
        backgroundColor: Theme.of(context).colorScheme.primary,
        title: Text(title),
      ),
      body: child,
      floatingActionButton: FloatingActionButton(
        onPressed: () {
          ref.read(counterProvider('a').notifier).increment();
        },
        tooltip: 'Increment',
        child: const Icon(Icons.add),
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _selectedIndex(context),
        onDestinationSelected: (int index) => _onDestinationSelected(index, context),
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
    );
  }

  static int _selectedIndex(BuildContext context) {
    final location = GoRouterState.of(context).uri.path;
    if (location.startsWith('/search')) {
      return 0;
    }
    if (location.startsWith('/conversation')) {
      return 1;
    }
    if (location.startsWith('/settings')) {
      return 2;
    }
    return 0;
  }

  void _onDestinationSelected(int index, BuildContext context) {
    final router = GoRouter.of(context);
    switch (index) {
      case 0:
        router.go('/search');
        break;
      case 1:
        router.go('/conversation');
        break;
      case 2:
        router.go('/settings');
        break;
    }
  }
}