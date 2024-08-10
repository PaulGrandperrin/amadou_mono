import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../providers/conversation.dart';
import '../providers/user.dart';

class ConversationPage extends HookConsumerWidget {
  final String userId;

  const ConversationPage({super.key, required this.userId});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final conversation = ref.watch(conversationProvider(userId));
    final user = ref.watch(userProvider(userId));



    return Scaffold(
      appBar: AppBar(
        title: Text(user.value?.name ?? ''),
        actions: [
          IconButton(
            onPressed: () {
            },
            icon: const Icon(Icons.more_vert),
          ),
        ],
      ),
      body: conversation.when(
        loading: () => const Text('Loading...'),
        error: (error, _) => Text('Error: $error'),
        data: (data) {
          final msgs = data.messages;

          return ListView.builder(
            itemCount: msgs.length,
            itemBuilder: (context, index) {
              final msg = msgs[index];
              return Container(
                padding: const EdgeInsets.only(left: 5, right: 5),
                alignment: msg.isFromMe ? Alignment.topRight : Alignment.topLeft,
                child: Container(
                  decoration: BoxDecoration(
                    borderRadius: BorderRadius.circular(20),
                    color: msg.isFromMe ? Colors.blue[200] : Colors.grey.shade200,
                  ),
                  padding: const EdgeInsets.all(12),
                  child: SelectableText(msg.text, style: const TextStyle(fontSize: 15)),
                )
              );
            },
          );
        },
      ),
    );
  }
} 