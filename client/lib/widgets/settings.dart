import 'package:amadou/providers/greetings.dart';
import 'package:material_ui/material_ui.dart';
import 'package:go_router/go_router.dart';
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
          const CounterWidget(name: "a"),
          const CounterWidget(name: "b"),
          const CounterWidget(name: "c"),
          const CounterWidget(name: "c"),
          Consumer(
            builder: (_, ref, _) {
              final c = ref.watch(greetingsProvider("Paul"));
              return Text(
                c.when(
                  data: (data) => data,
                  loading: () => 'Loading...',
                  error: (error, _) => 'Error: $error',
                ),
              );
            },
          ),
          ElevatedButton(
            onPressed: () {
              GoRouter.of(context).go("/settings/update_credentials");
            },
            child: const Text("Update credentials"),
          ),
          // FutureBuilder(
          //   future: () async {
          //     final c = ref.watch(rustClientProvider);
          //     return await c.greet(name: "Paul");
          //   }(),
          //   builder: (context, snapshot) {
          //     if (snapshot.hasData) {
          //       final data = snapshot.data!;
          //       return Text(data);
          //     } else if (snapshot.hasError) {
          //       final e = snapshot.error;
          //         switch (e) {
          //           case RpcError():
          //             return Text('message: ${e.message ?? '-'}, action: ${e.action}');
          //           default:
          //             return Text(e.toString());
          //         }
          //     } else {
          //       return const CircularProgressIndicator();
          //     }
          //   },
          // ),
        ],
      ),
    );
  }
}
