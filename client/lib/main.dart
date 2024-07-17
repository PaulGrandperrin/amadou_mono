import 'package:flutter/material.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'main.g.dart';

@riverpod
String helloWorld(HelloWorldRef ref) {
  return 'Hello, World!';
}

@riverpod
class Counter extends _$Counter {
  @override
  int build() => 42;
  void increment() {
    state++;
  }
  set value(int value) => state = value;
}

void main() {
  runApp(
    ProviderScope(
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
    //final counter = useState(0);
    final counter = ref.watch(counterProvider);
    final String value = ref.watch(helloWorldProvider);

    return Scaffold(
      appBar: AppBar(
        backgroundColor: Theme.of(context).colorScheme.primary,
        title: Text(title),
      ),
      body: Center(
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: <Widget>[
            Text(value),
            const Text(
              'You have pushed the button this many times:',
            ),
            Text(
              '${counter}',
              style: Theme.of(context).textTheme.headlineMedium,
            ),
          ],
        ),
      ),
      floatingActionButton: FloatingActionButton(
        onPressed: () {
          // counter.value++;
          ref.read(counterProvider.notifier).increment();
        },
        tooltip: 'Increment',
        child: const Icon(Icons.add),
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: counter % 3,
        onDestinationSelected: (int index) {
          //counter.value = index;
          ref.read(counterProvider.notifier).value = index;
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
