
import 'package:amadou/pages/error.dart';
import 'package:amadou/providers/db.dart';
import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

class ConversationPage extends HookConsumerWidget {
  final String userId;

  const ConversationPage({super.key, required this.userId});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return StreamBuilder(
      stream: ref.watch(dbProvider).watchConversation(userId),
      builder: (context, snapshot) {
        final conv = snapshot.data;
        // if (snapshot.connectionState == ConnectionState.waiting) {
        //   return const CircularProgressIndicator();
        // }
        
        // if (snapshot.hasError) {
        //   return ErrorPage(error: snapshot.error.toString());
        // }

        // if (conv == null) {
        //   return ErrorPage(error: 'Conversation not found');
        // }

        return Scaffold(
          appBar: AppBar(
            title: const Text('Conversation'),
            actions: [
              IconButton(
                onPressed: () {
                },
                icon: const Icon(Icons.more_vert),
              ),
            ],
           ),
           body: Center(
             child: conv != null ? Text(conv.messagesJson) : const CircularProgressIndicator(),
           ),
          // body: ListView.builder(
          //   itemCount: conv.length,
          //   itemBuilder: (context, index) {
          //     final msg = conv[index];
          //     return ListTile(
          //       leading: c ?? ""onst Icon(Icons.person),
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
    );
  }
} 