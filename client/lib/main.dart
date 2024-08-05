import 'package:flutter/material.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import 'database.dart';

part 'main.g.dart';

@riverpod
AppDatabase db(DbRef ref) {
  final database = AppDatabase();
  ref.onDispose(() => database.close());

  return database;
}

@riverpod
class Counter extends _$Counter {
  late final String _id;

  @override
  Stream<int> build(String id) {
    _id = id;
    final db = ref.watch(dbProvider);
    return db.watchCounter(id);
  }

  Future<void> increment() async {
    final db = ref.read(dbProvider);
    await db.incrementCounter(_id);
  }

  Future<void> set(int value) async {
    final db = ref.read(dbProvider);
    await db.setCounter(_id, value);
  }
}

class CounterWidget extends HookConsumerWidget {
  final String name;

  const CounterWidget({super.key, required this.name});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final counter = ref.watch(counterProvider(name));

    return TextButton(
      onPressed: () {
        ref.read(counterProvider(name).notifier).increment();
      },
      child:
        Text(
          counter.when(
            data: (data) => data.toString(),
            loading: () => 'Loading...',
            error: (error, _) => 'Error: $error',
          )
        )
    );
  }
}

void main() {
  runApp(
    const ProviderScope(
      child: MyApp()
    )
  );
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Amadou',
      theme: ThemeData(
        colorScheme: const ColorScheme.light(
          primary: Colors.redAccent,
          secondary: Colors.orangeAccent,
        ),
        useMaterial3: true,
      ),
      home: const MyHomePage(title: 'Amadou ❤️‍🔥'),
    );
  }
}

class MyHomePage extends HookConsumerWidget {
  const MyHomePage({super.key, required this.title});

  final String title;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final counter = ref.watch(counterProvider('a'));

    return Scaffold(
      appBar: AppBar(
        backgroundColor: Theme.of(context).colorScheme.primary,
        title: Text(title),
      ),
      body: const Center(
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: <Widget>[
            CounterWidget(name: "a"),
            CounterWidget(name: "b"),
            CounterWidget(name: "c"),
            CounterWidget(name: "c"),
          ],
        ),
      ),
      floatingActionButton: FloatingActionButton(
        onPressed: () {
          ref.read(counterProvider('a').notifier).increment();
        },
        tooltip: 'Increment',
        child: const Icon(Icons.add),
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: (counter.value ?? 0) % 3,
        onDestinationSelected: (int index) {
          ref.read(counterProvider('a').notifier).set(index);
        },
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
