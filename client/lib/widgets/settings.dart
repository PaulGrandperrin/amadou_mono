import 'package:amadou/widgets/animated_text.dart';
import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import 'counter.dart';

class SettingsWidget extends HookConsumerWidget {
  const SettingsWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return const Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: <Widget>[
          CounterWidget(name: "a"),
          CounterWidget(name: "b"),
          CounterWidget(name: "c"),
          CounterWidget(name: "c"),
        ],
      ),
    );
  }
}