import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../providers/conversations.dart';

import '../providers/counter.dart';

class EagerInit extends HookConsumerWidget {
  final Widget child;

  const EagerInit({super.key, required this.child});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    // Watch providers solely to keep them eagerly initialized while logged in.
    ref.watch(conversationsProvider);
    ref.watch(counterProvider('a'));

    return child;
  }
}
