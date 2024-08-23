import 'package:collection/collection.dart';
import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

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


class DeclarativeSliverAnimatedList<T> extends ConsumerStatefulWidget {
  final List<T> conversations;
  final ItemBuilder<T> itemBuilder; // AnimatedItemBuilder
  final ChildIndexGetter? findChildIndexCallback;

  const DeclarativeSliverAnimatedList({
    super.key,
    required this.conversations,
    required this.itemBuilder,
    this.findChildIndexCallback,
  });

  @override
  ConsumerState<DeclarativeSliverAnimatedList<T>> createState() => _DeclarativeSliverAnimatedListState<T>();
}

class _DeclarativeSliverAnimatedListState<T> extends ConsumerState<DeclarativeSliverAnimatedList<T>> {
  final GlobalKey<SliverAnimatedListState> _listKey = GlobalKey<SliverAnimatedListState>();
  late final ListModel<T> _list = ListModel<T>(
    listKey: _listKey,
    initialItems: widget.conversations as Iterable<T>,
    itemBuilder: widget.itemBuilder,
  );

  @override
  void initState() {
    super.initState();
    print("initState DeclarativeSliverAnimatedList");
  }

  @override
  void dispose() {
    print("dispose DeclarativeSliverAnimatedList");
    super.dispose();
  }

  @override
  void didUpdateWidget(DeclarativeSliverAnimatedList oldWidget) {
    super.didUpdateWidget(oldWidget as DeclarativeSliverAnimatedList<T>);
    if (!const ListEquality().equals(widget.conversations, oldWidget.conversations)) {
      print("updating ConversationsWidget from ${oldWidget.conversations} ");
      print("updating ConversationsWidget to   ${widget.conversations} ");

      for (final conv in widget.conversations) {
        if (!_list._items.contains(conv)) {
          print("inserting $conv");
          _list.insert(widget.conversations.indexOf(conv), conv);
        }
      }

      final itemsCopy = List<T>.from(_list._items);
      int offset = 0;
      for (final (i, conv) in itemsCopy.indexed) {
        if (!widget.conversations.contains(conv)) {
          print("removing  $conv");
          _list.removeAt(i-offset);
          offset++;
        }
      }
    }
    setState(() {
      // try remove
    });
  }


  @override
  Widget build(BuildContext context) => SliverAnimatedList( // Could have use an AnimatedList instead, just for future proofing if we later use more slivers. Also allows item to have some local state thanks to `findChildIndexCallback`.
    key: _listKey,
    initialItemCount: _list.length,
    findChildIndexCallback: widget.findChildIndexCallback,
    itemBuilder: (context, index, animation) => widget.itemBuilder(_list[index], context, animation, true),
  );
}
