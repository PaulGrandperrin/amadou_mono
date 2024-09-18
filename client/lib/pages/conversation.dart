import 'package:amadou/widgets/frosted_glass.dart';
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
      extendBodyBehindAppBar: true,
      extendBody: true,
      appBar: AppBar(
        title: Text(user.value?.name ?? ''),
        actions: [
          IconButton(
            onPressed: () {
            },
            icon: const Icon(Icons.more_vert),
          ),
        ],
        flexibleSpace: const FrostedGlass(),
        backgroundColor: Colors.transparent,
      ),
      body: Column(
        children: [
          Expanded(
            child: conversation.when(
              loading: () => const Text('Loading...'),
              error: (error, _) => Text('Error: $error'),
              data: (data) {
                final msgs = data.messages;
            
                return ListView.builder(
                  reverse: true, // Start from the bottom so that the latest messages are visible, when opening, and when the keyboard is shown slides up
                  itemCount: msgs.length,
                  itemBuilder: (context, index) {
                    final msg = msgs[msgs.length - index - 1]; // Reverse the order because we start from the bottom
                    return Container(
                      padding: const EdgeInsets.only(left: 5, right: 5),
                      alignment: msg.isFromMe ? Alignment.topRight : Alignment.topLeft,
                      child: Container(
                        decoration: BoxDecoration(
                          borderRadius: BorderRadius.circular(20),
                          color: msg.isFromMe ? Colors.blue[200] : Colors.grey.shade200,
                        ),
                        padding: const EdgeInsets.all(12),
                        child: Text(msg.text, style: const TextStyle(fontSize: 15)),
                      )
                    );
                  },
                );
              },
            ),
          ),
          Row(
            children: [
              IconButton(
                onPressed: () {},
                color: Colors.lightBlue,
                icon: const Icon(Icons.add),
              ),
              Expanded(
                child: TextField(
                  onTapOutside: (_) => FocusScope.of(context).unfocus(),
                  keyboardType: TextInputType.multiline,
                  maxLines: null,
                  decoration: const InputDecoration(
                    hintText: 'Write message...',
                    hintStyle: TextStyle(color: Colors.black54),
                    border: InputBorder.none,
                  ),
                ),
              ),
              IconButton(
                onPressed: () => showDialog(
                  context: context,
                  builder: (context) => AlertDialog(
                    title: const Text('Message sent'),
                    actions: [
                      TextButton(
                        onPressed: () => Navigator.of(context).pop(),
                        child: const Text('OK'),
                      ),
                    ],
                  ),
                ),
                color: Colors.lightBlue,
                icon: const Icon(Icons.send),
              )
            ],
          )
        ]
      ),
    );
  }
} 