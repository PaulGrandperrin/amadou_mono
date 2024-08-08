import 'package:amadou/pages/conversation.dart';
import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../providers/database.dart';

class ConversationListWidget extends HookConsumerWidget {
  const ConversationListWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final convList = ref.watch(conversationListProvider);

    return convList.when(
      loading: () => const CircularProgressIndicator(),
      error: (error, _) => Text('Error: $error'),
      data: (convList) => ListView.builder(
        itemCount: convList.length,
        itemBuilder: (context, index) {
          final conv = convList[index];
          return ListTile(
            leading: const Icon(Icons.person),
            title: Text(conv),
            subtitle: Text('(last message)'),
            trailing: const Icon(Icons.more_vert),
            dense: false,
            enabled: true,
            selected: false,
            onTap: () {
              Navigator.of(context).push(
                MaterialPageRoute(
                  builder: (context) => ConversationWidget(),
                ),
              );
            },
            onLongPress: (){},
          );
        },
      ),
    );
  }
} 