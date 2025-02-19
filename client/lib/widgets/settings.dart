import 'package:amadou/rust_ffi/ffi.dart';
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
          Text(greetSync(name: "Paul")),
          FutureBuilder(
            future: () async { return await greetAsyncRemote(name: "Paul");}(),
            builder: (context, snapshot) {
              if (snapshot.hasData) {
                final data = snapshot.data!;
                // return switch (data) {
                //   MyResult_Ok(:final field0) => Text(field0.message),
                //   MyResult_Err(:final field0) => Text((field0.message ?? 'Error without message') + ', action: ${field0.action}'),
                // };
                return Text(data.message);
              } else if (snapshot.hasError) {
                final e = snapshot.error;
                  switch (e) {
                    case RpcError():
                      return Text('${e.message ?? 'Error without message'}, action: ${e.action}');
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