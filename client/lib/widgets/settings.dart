import 'package:amadou/providers/rust_client.dart';
import 'package:amadou/rust_ffi/third_party/amadou_common_api.dart';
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
          FutureBuilder(
            future: () async {
              final c = ref.watch(ffiApiClientProvider);
              return await c.greet(name: "Paul");
            }(),
            builder: (context, snapshot) {
              if (snapshot.hasData) {
                final data = snapshot.data!;
                return Text(data);
              } else if (snapshot.hasError) {
                final e = snapshot.error;
                  switch (e) {
                    case RpcError():
                      return Text('message: ${e.message ?? '-'}, action: ${e.action}');
                    default:
                      return Text(e.toString());
                  }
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