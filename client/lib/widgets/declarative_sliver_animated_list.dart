import 'package:flutter/widgets.dart';

typedef ItemBuilder<E> = Widget Function(
  E item,
  BuildContext context,
  Animation<double> animation,
  bool inserting,
);

class DeclarativeSliverAnimatedList<T> extends StatefulWidget {
  final List<T> items;
  final ItemBuilder<T> itemBuilder;
  final ChildIndexGetter? findChildIndexCallback;
  final Duration insertDuration;
  final Duration removeDuration;

  const DeclarativeSliverAnimatedList({
    required this.itemBuilder,
    super.key,
    this.items = const [],
    this.findChildIndexCallback,
    this.insertDuration = const Duration(milliseconds: 300),
    this.removeDuration = const Duration(milliseconds: 300),
  });

  @override
  State<DeclarativeSliverAnimatedList<T>> createState() =>
      _DeclarativeSliverAnimatedListState<T>();
}

class _DeclarativeSliverAnimatedListState<T>
    extends State<DeclarativeSliverAnimatedList<T>> {
  final GlobalKey<SliverAnimatedListState> _listKey =
      GlobalKey<SliverAnimatedListState>();

  @override
  void didUpdateWidget(DeclarativeSliverAnimatedList<T> oldWidget) {
    super.didUpdateWidget(oldWidget);

    final newItems = widget.items;
    final oldItems = oldWidget.items;
    final listState = _listKey.currentState!;

    // TODO: checkout the Myer's diff algorithm for a more efficient way to do this (diffutil_dart)

    for (int oldIndex = 0; oldIndex < oldItems.length; oldIndex++) {
      final oldItem = oldItems[oldIndex];
      final newIndex = newItems.indexOf(oldItem);
      if (newIndex == -1) {
        // item not found in new list
        final removedItem = oldItems.removeAt(oldIndex);
        listState.removeItem(
          oldIndex,
          duration: const Duration(milliseconds: 800),
          (context, animation) =>
              widget.itemBuilder(removedItem, context, animation, false),
        );
        oldIndex--; // since we removed an item, we need to decrement the index
      }
    }

    for (final (newIndex, newItem) in newItems.indexed) {
      final oldIndex = oldItems.indexOf(newItem);
      if (oldIndex == -1) {
        // item not found in old list
        oldItems.insert(newIndex, newItem);
        listState.insertItem(
          newIndex,
          duration: const Duration(milliseconds: 800),
        );
      }
    }
  }

  @override
  Widget build(BuildContext context) => SliverAnimatedList(
    key: _listKey,
    initialItemCount: widget.items.length,
    findChildIndexCallback: widget.findChildIndexCallback,
    itemBuilder: (context, index, animation) =>
        widget.itemBuilder(widget.items[index], context, animation, true),
  );
}
