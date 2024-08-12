import 'package:amadou/pages/conversation.dart';
import 'package:amadou/providers/conversations.dart';
import 'package:flutter/material.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../providers/user.dart';

class ConversationListWidget extends HookConsumerWidget {
  const ConversationListWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final conversations = ref.watch(conversationsProvider).value ?? [];
    final filterController = useTextEditingController();
    final filterText = useState('');
    final filterFocus = useFocusNode();

    final filteredConversations = useMemoized(() {
      final filter = filterController.text.toLowerCase();
      if (filter.isEmpty) {
        return conversations;
      }
      return conversations.where((conversation) {
        final username = ref.watch(userProvider(conversation.userId)).value?.name ?? '';
        return username.toLowerCase().contains(filter);
      }).toList();
    }, [filterController.text, conversations]); 

    return Column(
      children: [
        Row(
          children: [
            const Icon(Icons.filter_list),
            Expanded(
              child: TextField(
                focusNode: filterFocus,
                controller: filterController,
                autocorrect: false,
                autofillHints: const [
                  AutofillHints.nickname,
                  AutofillHints.givenName,
                  AutofillHints.name,
                  AutofillHints.username
                ],
                keyboardType: TextInputType.name,
                decoration: const InputDecoration(
                  hintText: 'Filter...',
                  border: InputBorder.none,
                ),
                onChanged: (value) {
                  filterText.value = value;
                },
                onTapOutside: (_) => filterFocus.unfocus(),
              ),
            ),
            IconButton(
              icon: const Icon(Icons.clear),
              color: Colors.grey,
              onPressed: () {
                filterText.value = '';
                filterController.clear();
              },
            )
          ],
        ),
        Expanded(
          child: ListView.builder(
            itemCount: filteredConversations.length,
            itemBuilder: (context, index) {
              final conv = filteredConversations[index];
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
          ),
        ),
      ],
    );
  }
} 