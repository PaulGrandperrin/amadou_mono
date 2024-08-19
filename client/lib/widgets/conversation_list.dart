import 'package:amadou/providers/conversations.dart';
import 'package:amadou/widgets/tile_transition.dart';
import 'package:flutter/material.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:tuple/tuple.dart';

import '../models/conversation.dart';
import '../services/drift.dart' as drift;

class ConversationListWidget extends HookConsumerWidget {
  static const animationDuration = Duration(milliseconds: 500);
  const ConversationListWidget({super.key});

  Widget _buildConversationTile(BuildContext context, Conversation conv, drift.User user) {
    return ListTile(
      leading: const Icon(Icons.person),
      title: Text(user.name),
      subtitle: conv.messages.isNotEmpty
          ? Text(
              "${conv.messages.last.isFromMe ? "You" : user.name}: ${conv.messages.last.text}",
              style: TextStyle(color: Colors.grey[400]),
            )
          : null,
      trailing: const Icon(Icons.more_vert),
      dense: false,
      enabled: true,
      selected: false,
      onTap: () {
        GoRouter.of(context).go('/conversation/${conv.userId}');
      },
      onLongPress: () {},
    );
  }

  List<Tuple2<Conversation, drift.User>> _onFilterChange(
    GlobalKey<AnimatedListState> animatedListKey,
    String filterText,
    List<Tuple2<Conversation, drift.User>> conversations,
    List<Tuple2<Conversation, drift.User>> oldFilteredConversations,
  ) {
      final filterNormalized = filterText.toLowerCase();
      final newFilteredConversations = filterNormalized.isEmpty
          ? conversations
          : conversations.where((conversation) => conversation.item2.name.toLowerCase().contains(filterNormalized)).toList();

      // Determine which items to remove
      oldFilteredConversations.reversed
        .where((oldConv) => !newFilteredConversations.contains(oldConv))
        .forEach((oldConv) {
          animatedListKey.currentState?.removeItem(
            oldFilteredConversations.indexOf(oldConv),
            (context, animation) => TileTransition(
              animation: animation,
              child: _buildConversationTile(context, oldConv.item1, oldConv.item2)
            ),
            duration: animationDuration,
          );
        });

      // Determine which items to add
      newFilteredConversations.asMap().forEach((index, conversation) {
        if (!oldFilteredConversations.contains(conversation)) {
          animatedListKey.currentState?.insertItem(
            index,
            duration: animationDuration,
          );
        }
      });

      return newFilteredConversations;
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final conversations = ref.watch(conversationsProvider).value ?? [];
    final filterController = useTextEditingController();
    final filterFocus = useFocusNode();
    final animatedListKey = useState(GlobalKey<AnimatedListState>()).value;
    final filteredConversations = useState<List<Tuple2<Conversation, drift.User>>>(conversations);

    useEffect(() {
      filteredConversations.value = _onFilterChange(
        animatedListKey,
        filterController.text,
        conversations,
        filteredConversations.value,
      );
    }, [conversations]);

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
                  filteredConversations.value = _onFilterChange(
                    animatedListKey,
                    value,
                    conversations,
                    filteredConversations.value,
                  );
                },
                onTapOutside: (_) => filterFocus.unfocus(),
              ),
            ),
            IconButton(
              icon: const Icon(Icons.clear),
              color: Colors.grey,
              onPressed: () {
                filterController.clear();
                filteredConversations.value = _onFilterChange(
                  animatedListKey,
                  '',
                  conversations,
                  filteredConversations.value,
                );
              },
            )
          ],
        ),
        Expanded(
          child: AnimatedList(
            key: animatedListKey,
            initialItemCount: filteredConversations.value.length,
            itemBuilder: (context, index, animation) {
              final conv = filteredConversations.value[index];
              return TileTransition(
                animation: animation,
                child: _buildConversationTile(context, conv.item1, conv.item2)
              );
            },
          ),
        ),
      ],
    );
  }
} 