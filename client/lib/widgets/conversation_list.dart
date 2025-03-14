import 'package:amadou/widgets/media_query_padding.dart';
import 'package:flutter/material.dart';
import 'package:flutter_hooks/flutter_hooks.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:tuple/tuple.dart';

import '../models/conversation.dart';
import '../providers/conversations.dart';
import '../services/drift.dart' as drift;
import 'animated_filter.dart';
import 'declarative_sliver_animated_list.dart';


class ConversationListWidget extends HookConsumerWidget {
  const ConversationListWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scrollController = useScrollController();
    final animController = useAnimationController(duration: const Duration(milliseconds: 500));
    final animatedTopPadding = CurvedAnimation(parent: animController, curve: Curves.easeInOutCubicEmphasized).drive(Tween(begin: 0.0, end: 60.0));

    final filterText = useState('');

    final convs = ref.watch(conversationsProvider).valueOrNull ?? [];

    final filterNormalized = filterText.value.toLowerCase();
    final filteredConvs = convs.where((conv) => conv.item2.name.toLowerCase().contains(filterNormalized)).toList();

    return Stack(
      children: [
        RawScrollbar(
          radius: const Radius.circular(10),
          controller: scrollController,
          mainAxisMargin: 15,
          child: CustomScrollView( // Mandatory for Slivers
            physics: const RangeMaintainingScrollPhysics().applyTo(const BouncingScrollPhysics()),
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
            // onLongPress: () {},
          ),
        ),
      ),
    );
  }
}
