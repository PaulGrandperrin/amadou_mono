
import 'package:collection/collection.dart';
import 'package:flutter/material.dart';
import 'package:flutter_animate/flutter_animate.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:tuple/tuple.dart';

import '../models/conversation.dart';
import '../providers/conversations.dart';
import '../services/drift.dart' as drift;

typedef ItemBuilder<E> = Widget Function(E item, BuildContext context, Animation<double> animation, bool inserting);

class ListModel<E> {
  ListModel({
    required this.listKey,
    required this.itemBuilder,
    Iterable<E>? initialItems,
  }) : _items = List<E>.from(initialItems ?? <E>[]);

  final GlobalKey<SliverAnimatedListState> listKey;
  final ItemBuilder<E> itemBuilder;
  final List<E> _items;

  SliverAnimatedListState get _animatedList => listKey.currentState!;

  void insert(int index, E item) {
    _items.insert(index, item);
    _animatedList.insertItem(index, duration: const Duration(milliseconds: 800));
  }

  E removeAt(int index) {
    final E removedItem = _items.removeAt(index);
    if (removedItem != null) {
      _animatedList.removeItem(
        index,
        duration: const Duration(milliseconds: 800),
        (BuildContext context, Animation<double> animation) => itemBuilder(removedItem, context, animation, false),
      );
    }
    return removedItem;
  }

  int get length => _items.length;

  E operator [](int index) => _items[index];

  int indexOf(E item) => _items.indexOf(item);
  int indexWhere(bool Function(E) test) => _items.indexWhere(test);
}


class ConversationListWidget extends HookConsumerWidget {
  const ConversationListWidget({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final convs = ref.watch(conversationsProvider);

    return ConversationsWidget(convs.value ?? []);
  }
}

class ConversationsWidget extends ConsumerStatefulWidget {
  final List<Tuple2<Conversation, drift.User>> conversations;
  const ConversationsWidget(this.conversations, {super.key});

  @override
  ConsumerState<ConversationsWidget> createState() => _SearchWidgetState();
}

class _SearchWidgetState extends ConsumerState<ConversationsWidget> {
  final GlobalKey<SliverAnimatedListState> _listKey = GlobalKey<SliverAnimatedListState>();
  late final ListModel<Tuple2<Conversation, drift.User>> _list = ListModel<Tuple2<Conversation, drift.User>>(
    listKey: _listKey,
    initialItems: widget.conversations,
    itemBuilder: _buildConversationTile,
  );

  late final TextEditingController filterController = TextEditingController();
  late final FocusNode filterFocus = FocusNode();

  @override
  void initState() {
    super.initState();
    print("initState ConversationsWidget");
  }

  @override
  void dispose() {
    filterController.dispose();
    filterFocus.dispose();
    super.dispose();
  }

  @override
  void didUpdateWidget(ConversationsWidget oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (!ListEquality().equals(widget.conversations, oldWidget.conversations)) {
      print("updating ConversationsWidget from ${oldWidget.conversations} ");
      print("updating ConversationsWidget to ${widget.conversations} ");
      _onChanged();
    }
  }

  void _onChanged() {
    setState(() {
      
    });
    print("state of _list: ${_list._items}");
    final convs = widget.conversations;

    final filterNormalized = filterController.text.toLowerCase();
    final filteredConvs = convs.where((conv) => conv.item2.name.toLowerCase().contains(filterNormalized)).toList();

    for (final conv in filteredConvs) {
      if (!_list._items.contains(conv)) {
        print("inserting $conv");
        _list.insert(filteredConvs.indexOf(conv), conv);
      }
    }

    final itemsCopy = List<Tuple2<Conversation, drift.User>>.from(_list._items);
    int offset = 0;
    for (final (i, conv) in itemsCopy.indexed) {
      if (!filteredConvs.contains(conv)) {
        print("removing $conv");
        _list.removeAt(i-offset);
        offset++;
      }
    }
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

  @override
  Widget build(BuildContext context) {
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
                  hintStyle: TextStyle(color: Colors.grey),
                  hintFadeDuration: Durations.medium1,
                  border: InputBorder.none,
                ),
                onChanged: (_) => _onChanged(),
                onTapOutside: (_) => filterFocus.unfocus(),
              ),
            ),
            IconButton(
              icon: const Icon(Icons.clear),
              color: Colors.grey[600],
              onPressed: () {
                filterController.clear();
                _onChanged();
              },
            ).animate(target: filterController.text.isEmpty ? 0 : 1).rotate(duration: Duration(milliseconds: 800), begin: 0.50, curve: Curves.easeInOut).scale().fade(),
          ],
        ),
        Expanded(
          child: CustomScrollView( // Mandatory for Slivers
            slivers: <Widget>[
              SliverAnimatedList( // Could have use an AnimatedList instead, just for future proofing if we later use more slivers. Also allows item to have some local state thanks to `findChildIndexCallback`.
                key: _listKey,
                findChildIndexCallback: (key) {  // for items to have local state, see related issue: https://github.com/flutter/flutter/issues/153922
                  final k = (key as ValueKey).value as String;
                  final i = _list.indexWhere((conv) => conv.item1.userId == k);
                  return i == -1 ? null : i;
                },
                initialItemCount: _list.length,
                itemBuilder: (context, index, animation) => _buildConversationTile(_list[index], context, animation, true),
              ),
            ],
          ),
        ),
      ],
    );
  }
}
