import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../providers/conversations.dart';

import '../providers/counter.dart';

class EagerInit extends ConsumerWidget {
  final Widget child;

  const EagerInit({super.key, required this.child});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    if (ref.watch(conversationsProvider).isLoading ||
        ref.watch(counterProvider('a')).isLoading) {
      return const Scaffold(
        body: Center(child: CircularProgressIndicator()),
      );
    } else {
      return child;
    }
  }
}
