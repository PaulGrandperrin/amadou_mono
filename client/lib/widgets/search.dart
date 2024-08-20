import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';


class SearchWidget extends HookConsumerWidget {
  const SearchWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return const Center(
      child: Text("Search"),
    );
  }
}
