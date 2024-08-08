
import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../providers/database.dart';

class ConversationWidget extends HookConsumerWidget {
  const ConversationWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
     final conv = ref.watch(conversationProvider);

    return Scaffold(
      appBar: AppBar(
        title: const Text('Conversations'),
        actions: [
          IconButton(
            onPressed: () {
            },
            icon: const Icon(Icons.more_vert),
          ),
        ],
       ),
      body: conv.when(
        loading: () => const CircularProgressIndicator(),
        error: (error, _) => Text('Error: $error'),
        data: (conv) => ListView.builder(
          itemCount: conv.length,
          itemBuilder: (context, index) {
            final msg = conv[index];
            return ListTile(
              leading: const Icon(Icons.person),
              title: Text(msg),
              trailing: const Icon(Icons.more_vert),
              dense: false,
              enabled: true,
              selected: false,
              onLongPress: (){},
            );
          },
        ),
      ),
    );
  }
} 