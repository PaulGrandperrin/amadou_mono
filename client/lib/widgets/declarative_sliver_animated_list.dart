import 'package:collection/collection.dart';
import 'package:flutter/material.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

typedef ItemBuilder<E> = Widget Function(E item, BuildContext context, Animation<double> animation, bool inserting);

class DeclarativeSliverAnimatedList<T> extends ConsumerStatefulWidget {
  final List<T> items;
  final ItemBuilder<T> itemBuilder;
  final ChildIndexGetter? findChildIndexCallback;

  const DeclarativeSliverAnimatedList({
    super.key,
    required this.items,
    required this.itemBuilder,
    this.findChildIndexCallback,
  });

  @override
  ConsumerState<DeclarativeSliverAnimatedList<T>> createState() => _DeclarativeSliverAnimatedListState<T>();
}

class _DeclarativeSliverAnimatedListState<T> extends ConsumerState<DeclarativeSliverAnimatedList<T>> {
  final GlobalKey<SliverAnimatedListState> _listKey = GlobalKey<SliverAnimatedListState>();

  @override
  void didUpdateWidget(DeclarativeSliverAnimatedList oldWidget) {
    super.didUpdateWidget(oldWidget as DeclarativeSliverAnimatedList<T>);

    final newItems = widget.items;
    final oldItems = oldWidget.items;
    final listState = _listKey.currentState!;

    print("oldItems: $oldItems");
    print("newItems: $newItems");

    for (final conv in newItems) {
      if (!oldItems.contains(conv)) {
        final index = newItems.indexOf(conv);
        print("inserting $conv at $index");
        oldItems.insert(index, conv);
        listState.insertItem(index, duration: const Duration(milliseconds: 800));
      }
    }

    final itemsCopy = List<T>.from(oldItems);
    int offset = 0;
    for (final (i, conv) in itemsCopy.indexed) {
      if (!newItems.contains(conv)) {
        final removedItem = oldItems.removeAt(i-offset);
        print("removing $removedItem at ${i-offset}");
        if (removedItem != null) {
          listState.removeItem(
            i-offset,
            duration: const Duration(milliseconds: 800),
            (context, animation) => widget.itemBuilder(removedItem, context, animation, false),
          );
        }
        offset++;
      }
    }
  }

  @override
  Widget build(BuildContext context) => SliverAnimatedList(
    key: _listKey,
    initialItemCount: widget.items.length,
    findChildIndexCallback: widget.findChildIndexCallback,
    itemBuilder: (context, index, animation) => widget.itemBuilder(widget.items[index], context, animation, true),
  );
}
