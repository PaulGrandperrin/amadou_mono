import 'package:amadou/widgets/frosted_glass.dart';
import 'package:amadou/widgets/media_query_padding.dart';
import 'package:flutter/material.dart';
import 'package:flutter_animate/flutter_animate.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:tuple/tuple.dart';

import '../models/conversation.dart';
import '../providers/conversations.dart';
import '../services/drift.dart' as drift;
import 'declarative_sliver_animated_list.dart';


class ConversationListWidget extends HookConsumerWidget {
  const ConversationListWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final filterController = useTextEditingController();
    final scrollController = useScrollController();
    final filterFocus = useFocusNode();
    final filterText = useState('');

    final convs = ref.watch(conversationsProvider).value ?? [];

    final filterNormalized = filterText.value.toLowerCase();
    final filteredConvs = convs.where((conv) => conv.item2.name.toLowerCase().contains(filterNormalized)).toList();

    return Stack(
      children: [
        MediaQueryPadding(
          top: 40,
          bottom: 0,
          child: Scrollbar(
            child: CustomScrollView( // Mandatory for Slivers
            controller: scrollController,
              slivers: <Widget>[
                SliverSafeArea(
                  sliver: DeclarativeSliverAnimatedList(
                    findChildIndexCallback: (key) {  // for items to have local state, see related issue: https://github.com/flutter/flutter/issues/153922
                      final k = (key as ValueKey<String>).value;
                      final i = convs.indexWhere((conv) => conv.item1.userId == k);
                      return i == -1 ? null : i;
                    },
                    itemBuilder: _buildConversationTile,
                    items: filteredConvs,
                    insertDuration: const Duration(milliseconds: 800),
                    removeDuration: const Duration(milliseconds: 800),
                  ),
                ),
              ],
            ),
          ),
        ),
        SafeArea(
          child: FrostedGlass(
            child: Container(
              height: 40,
              color: Colors.transparent,
              child: Row(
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
                        hintStyle: TextStyle(color: Colors.grey),
                        hintFadeDuration: Durations.medium1,
                        border: InputBorder.none,
                      ),
                      onChanged: (_) {
                        filterText.value = filterController.text;
                        scrollController.animateTo(0, duration: Duration(milliseconds: 500), curve: Curves.ease);
                      },
                      onTap: () {
                        scrollController.animateTo(0, duration: Duration(milliseconds: 500), curve: Curves.ease);
                      },
                      onTapOutside: (_) => filterFocus.unfocus(),
                    ),
                  ),
                  IconButton(
                    icon: const Icon(Icons.clear),
                    color: Colors.grey[600],
                    onPressed: () {
                      filterController.clear();
                      filterText.value = filterController.text;
                    },
                  ).animate(target: filterController.text.isEmpty ? 0 : 1).rotate(duration: Duration(milliseconds: 800), begin: 0.50, curve: Curves.easeInOut).scale().fade(),
                ],
              ),
            ),
          ),
        ),
      ],
    );
  }

  Widget _buildConversationTile(Tuple2<Conversation, drift.User> conv, BuildContext context, Animation<double> animation, bool inserting) {
    return SizeTransition(
      key: inserting ? ValueKey(conv.item1.userId) : null,
      sizeFactor: animation.drive(CurveTween(curve: Curves.easeInOutCubic)),
      child: SlideTransition(
        position: Tween<Offset>(begin: const Offset(1,0), end: const Offset(0,0)).animate(CurvedAnimation(
          parent: animation,
          curve: Curves.easeOutCubic,
        )),
        child: FadeTransition(
          opacity: Tween<double>(begin: 0, end: 1).animate(CurvedAnimation(
            parent: animation,
            curve: const Interval(0.5, 1.0),
          )),
          child: ListTile(
            key: ValueKey(conv.item1.userId),
            leading: const Icon(Icons.person),
            title: Text(conv.item2.name),
            subtitle: conv.item1.messages.isNotEmpty
                ? Text(
                    "${conv.item1.messages.last.isFromMe ? "You" : conv.item2.name}: ${conv.item1.messages.last.text}",
                    style: TextStyle(color: Colors.grey[400]),
                  )
                : null,
            // trailing: const Icon(Icons.more_vert),
            // trailing: Test(),
            dense: false,
            enabled: true,
            selected: false,
            onTap: () {
              GoRouter.of(context).go('/conversation/${conv.item1.userId}');
            },
            onLongPress: () {},
          ),
        ),
      ),
    );
  }
}
