import 'package:amadou/widgets/media_query_padding.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

import '../models/conversation.dart';
import '../providers/conversations.dart';
import 'animated_filter.dart';
import 'declarative_sliver_animated_list.dart';

class ConversationListWidget extends HookConsumerWidget {
  const ConversationListWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scrollController = useScrollController();
    final animController = useAnimationController(
      duration: const Duration(milliseconds: 500),
    );
    final animatedTopPadding = animController.drive(
      Tween<double>(
        begin: 0.0,
        end: 60.0,
      ).chain(CurveTween(curve: Curves.easeInOutCubicEmphasized)),
    );

    final filterText = useState('');

    final convs = ref.watch(conversationsProvider).value ?? const [];

    final filterNormalized = filterText.value.toLowerCase();
    final filteredConvs = filterNormalized.isEmpty
        ? convs
        : convs
              .where(
                (conv) => conv.correspondantName.toLowerCase().contains(
                  filterNormalized,
                ),
              )
              .toList();

    return Stack(
      children: [
        RawScrollbar(
          radius: const Radius.circular(10),
          controller: scrollController,
          mainAxisMargin: 15,
          child: CustomScrollView(
            // Mandatory for Slivers
            physics: const RangeMaintainingScrollPhysics().applyTo(
              const BouncingScrollPhysics(),
            ),
            controller: scrollController,
            slivers: <Widget>[
              AnimatedBuilder(
                animation: animController,
                builder: (context, child) => MediaQueryPadding(
                  addValues: true,
                  top: animatedTopPadding.value,
                  bottom: 0,
                  child: child!,
                ),
                child: SliverSafeArea(
                  sliver: DeclarativeSliverAnimatedList<Conversation>(
                    itemKey: (conv) => conv.userId,
                    findChildIndexCallback: (key) {
                      // for items to have local state, see related issue: https://github.com/flutter/flutter/issues/153922
                      if (key is! ValueKey<String>) return null;
                      final i = filteredConvs.indexWhere(
                        (conv) => conv.userId == key.value,
                      );
                      return i == -1 ? null : i;
                    },
                    itemBuilder: (conv, context, animation, inserting) =>
                        _ConversationTile(
                          key: inserting ? ValueKey(conv.userId) : null,
                          conversation: conv,
                          animation: animation,
                        ),
                    items: filteredConvs,
                    insertDuration: const Duration(milliseconds: 800),
                    removeDuration: const Duration(milliseconds: 800),
                  ),
                ),
              ),
            ],
          ),
        ),
        SafeArea(
          child: Container(
            padding: const EdgeInsets.only(top: 15),
            alignment: Alignment.topCenter,
            child: AnimatedFilter(
              text: "Filter",
              scrollController: scrollController,
              onChanged: (value) {
                filterText.value = value;
              },
              onActivated: () => animController.forward(),
              onDesactivated: () => animController.reverse(),
            ),
          ),
        ),
      ],
    );
  }
}

class _ConversationTile extends StatelessWidget {
  const _ConversationTile({
    required this.conversation,
    required this.animation,
    super.key,
  });

  final Conversation conversation;
  final Animation<double> animation;

  @override
  Widget build(BuildContext context) {
    return SizeTransition(
      sizeFactor: animation.drive(CurveTween(curve: Curves.easeInOutCubic)),
      child: SlideTransition(
        position: animation.drive(
          Tween<Offset>(
            begin: const Offset(1, 0),
            end: Offset.zero,
          ).chain(CurveTween(curve: Curves.easeOutCubic)),
        ),
        child: FadeTransition(
          opacity: animation.drive(CurveTween(curve: const Interval(0.5, 1.0))),
          child: ListTile(
            key: ValueKey(conversation.userId),
            leading: const Icon(Icons.person),
            title: Text(conversation.correspondantName),
            subtitle: conversation.messages.isNotEmpty
                ? Text(
                    "${conversation.messages.last.isFromMe ? "You" : conversation.correspondantName}: ${conversation.messages.last.text}",
                    style: TextStyle(color: Colors.grey[400]),
                  )
                : null,
            // trailing: const Icon(Icons.more_vert),
            // trailing: Test(),
            dense: false,
            enabled: true,
            selected: false,
            onTap: () {
              GoRouter.of(context).go('/conversation/${conversation.userId}');
            },
            // onLongPress: () {},
          ),
        ),
      ),
    );
  }
}
