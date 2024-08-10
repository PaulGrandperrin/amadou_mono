import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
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

    final scrollController = useScrollController();

    // scroll to bottom when the page is first loaded or when there's some change
    useEffect(() {
        SchedulerBinding.instance.addPostFrameCallback((_) {
          if (scrollController.hasClients) {
            scrollController.animateTo(
              scrollController.position.maxScrollExtent,
              duration: const Duration(milliseconds: 1000),
              curve: Curves.easeOutCubic
            );
          }
        });
      return null;
    }, [conversation.value]);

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
      body: Column(
        children: [
          Expanded(
            child: conversation.when(
              loading: () => const Text('Loading...'),
              error: (error, _) => Text('Error: $error'),
              data: (data) {
                final msgs = data.messages;
            
                return ListView.builder(
                  controller: scrollController,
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
                        child: Text(msg.text, style: const TextStyle(fontSize: 15)),
                      )
                    );
                  },
                );
              },
            ),
          ),
          SizedBox(
            height: 60,
            child: Row(
              children: [
                IconButton(
                  onPressed: () {},
                  color: Colors.lightBlue,
                  icon: const Icon(Icons.add),
                ),
                Expanded(
                  child: TextField(
                    onSubmitted: (value) {
                      debugPrint(value);
                    },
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
                      title: Text('Message sent'),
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
            ),
          )
        ]
      ),
    );
  }
} 