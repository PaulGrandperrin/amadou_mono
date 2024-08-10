import 'package:amadou/pages/conversation.dart';
import 'package:amadou/providers/conversations.dart';
import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../providers/user.dart';

class ConversationListWidget extends HookConsumerWidget {
  const ConversationListWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final conversations = ref.watch(conversationsProvider).value ?? [];

    return ListView.builder(
      itemCount: conversations.length,
      itemBuilder: (context, index) {
        final conv = conversations[index];
        final userName = ref.watch(userProvider(conv.userId)).value?.name ?? '';
        return ListTile(
          leading: const Icon(Icons.person),
          title: Text(userName),
          subtitle: conv.messages.isNotEmpty ? Text("${conv.messages.last.isFromMe ? "You" : userName}: ${conv.messages.last.text}", style: TextStyle(color: Colors.grey[400]) ) : null,
          trailing: const Icon(Icons.more_vert),
          dense: false,
          enabled: true,
          selected: false,
          onTap: () {
            Navigator.of(context).push(
              MaterialPageRoute(
                builder: (context) => ConversationPage(userId: conv.userId)
              ),
            );
          },
          onLongPress: (){},
        );
      },
    );
  }
} 