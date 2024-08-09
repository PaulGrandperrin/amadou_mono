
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
       body: Center(
         child: Text(conversation.when(
            data: (data) => data.toString(),
            loading: () => 'Loading...',
            error: (error, _) => 'Error: $error',
         )),
       ),
      // body: ListView.builder(
      //   itemCount: conv.length,
      //   itemBuilder: (context, index) {
      //     final msg = conv[index];
      //     return ListTile(
      //       leading: const Icon(Icons.person),
      //       title: Text(msg),
      //       trailing: const Icon(Icons.more_vert),
      //       dense: false,
      //       enabled: true,
      //       selected: false,
      //       onLongPress: (){},
      //     );
      //   },
      // ),
    );
    
    
  }
} 