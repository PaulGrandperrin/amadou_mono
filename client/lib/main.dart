import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import 'pages/home.dart';
import 'widgets/eager_init.dart';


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
      home: const EagerInit(
        child: HomePage(title: 'Amadou ❤️‍🔥'),
      ),
    );
  }
}
