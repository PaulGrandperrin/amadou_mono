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
  final Object Function(T item)? itemKey;
  final ChildIndexGetter? findChildIndexCallback;
  final Duration insertDuration;
  final Duration removeDuration;

  const DeclarativeSliverAnimatedList({
    required this.itemBuilder,
    super.key,
    this.items = const [],
    this.itemKey,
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
  late List<T> _items;

  Object? _keyOf(T item) => widget.itemKey?.call(item) ?? item;

  @override
  void initState() {
    super.initState();
    _items = List<T>.of(widget.items);
  }

  @override
  void didUpdateWidget(DeclarativeSliverAnimatedList<T> oldWidget) {
    super.didUpdateWidget(oldWidget);

    final newItems = widget.items;
    final listState = _listKey.currentState;
    if (listState == null) {
      _items = List<T>.of(newItems);
      return;
    }

    // TODO: checkout the Myer's diff algorithm for a more efficient way to do this (diffutil_dart)

    final remainingNewCounts = <Object?, int>{};
    for (final item in newItems) {
      final key = _keyOf(item);
      remainingNewCounts[key] = (remainingNewCounts[key] ?? 0) + 1;
    }

    for (var oldIndex = 0; oldIndex < _items.length; oldIndex++) {
      final oldItem = _items[oldIndex];
      final key = _keyOf(oldItem);
      final remaining = remainingNewCounts[key] ?? 0;
      if (remaining > 0) {
        remainingNewCounts[key] = remaining - 1;
      } else {
        final removedItem = _items.removeAt(oldIndex);
        listState.removeItem(
          oldIndex,
          duration: widget.removeDuration,
          (context, animation) =>
              widget.itemBuilder(removedItem, context, animation, false),
        );
        oldIndex--;
      }
    }

    final keptOldCounts = <Object?, int>{};
    for (final item in _items) {
      final key = _keyOf(item);
      keptOldCounts[key] = (keptOldCounts[key] ?? 0) + 1;
    }

    for (final (newIndex, newItem) in newItems.indexed) {
      final key = _keyOf(newItem);
      final kept = keptOldCounts[key] ?? 0;
      if (kept > 0) {
        keptOldCounts[key] = kept - 1;
      } else {
        _items.insert(newIndex, newItem);
        listState.insertItem(newIndex, duration: widget.insertDuration);
      }
    }

    _items = List<T>.of(newItems);
  }

  @override
  Widget build(BuildContext context) => SliverAnimatedList(
    key: _listKey,
    initialItemCount: _items.length,
    findChildIndexCallback: widget.findChildIndexCallback,
    itemBuilder: (context, index, animation) =>
        widget.itemBuilder(_items[index], context, animation, true),
  );
}
