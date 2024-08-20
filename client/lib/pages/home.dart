import 'package:amadou/providers/conversations.dart';
import 'package:amadou/providers/db.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../models/conversation.dart';
import '../providers/counter.dart';
import '../services/drift.dart' as drift;

class HomePage extends HookConsumerWidget {
  final StatefulNavigationShell navigationShell;
  
  const HomePage({super.key, required this.title, required this.navigationShell});

  final String title;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return Scaffold(
      appBar: AppBar(
        backgroundColor: Theme.of(context).colorScheme.primary,
        title: Text(title),
      ),
      body: navigationShell,
      floatingActionButton: FloatingActionButton(
        onPressed: () async {
          // ref.read(counterProvider('a').notifier).increment();
          await ref.read(dbProvider).addUser(drift.User(id: '0', name: 'John Doe'));
          ref.read(conversationsProvider.notifier).add(Conversation(userId: '0', messages: []));
        },
        tooltip: 'Increment',
        child: const Icon(Icons.add),
      ),
      bottomNavigationBar: NavigationBar(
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
    );
  }
}