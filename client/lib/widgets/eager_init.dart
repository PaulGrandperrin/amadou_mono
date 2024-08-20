import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../providers/conversations.dart';

import '../providers/counter.dart';

class EagerInit extends HookConsumerWidget {
  final Widget child;

  const EagerInit({super.key, required this.child});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final convs = ref.watch(conversationsProvider);
    final c = ref.watch(counterProvider('a'));

    return child; 

    // if (convs.isLoading ||
    //     c.isLoading) {
    //   return const Scaffold(
    //     body: Center(child: CircularProgressIndicator()),
    //   );
    // } else {
    //   return child;
    // }
  }
}
