
import 'package:material_ui/material_ui.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../providers/counter.dart';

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