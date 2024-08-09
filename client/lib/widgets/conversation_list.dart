import 'package:amadou/pages/conversation.dart';
import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../providers/db.dart';
import '../providers/user.dart';

class ConversationListWidget extends HookConsumerWidget {
  const ConversationListWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return StreamBuilder(
      stream: ref.watch(dbProvider).watchConversations(),
      builder: (context, snapshot) {
        final conversations = snapshot.data ?? [];

        return ListView.builder(
          itemCount: conversations.length,
          itemBuilder: (context, index) {
            final conv = conversations[index];
            return ListTile(
              leading: const Icon(Icons.person),
              title: Text(ref.watch(userProvider(conv.userId)).value?.name ?? ''),
              subtitle: Text(conv.messagesJson),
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
      },
    );
  }
} 