import 'package:amadou/src/rust/api.dart';
import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import 'counter.dart';

class SettingsWidget extends HookConsumerWidget {
  const SettingsWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return Center(
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        children: <Widget>[
          CounterWidget(name: "a"),
          CounterWidget(name: "b"),
          CounterWidget(name: "c"),
          CounterWidget(name: "c"),
          Text(greetSync(name: "Paul")),
          FutureBuilder(
            future: greetAsyncRemote(name: "Paul"),
            builder: (context, snapshot) {
              if (snapshot.hasData) {
                return Text(snapshot.data!);
              } else {
                return const CircularProgressIndicator();
              }
            },
          ),
        ],
      ),
    );
  }
}