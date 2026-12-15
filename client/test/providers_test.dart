import 'dart:async';
import 'dart:typed_data';

import 'package:amadou/providers/conversation.dart';
import 'package:amadou/providers/conversations.dart';
import 'package:amadou/providers/counter.dart';
import 'package:amadou/providers/db.dart';
import 'package:amadou/providers/kv.dart';
import 'package:amadou/providers/user.dart';
import 'package:amadou/services/drift.dart' as drift;
import 'package:flutter_test/flutter_test.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';

class _FakeAppDatabase extends Fake implements drift.AppDatabase {
  final Map<String, StreamController<drift.User>> _userControllers = {};
  final StreamController<List<drift.Conversation>> _conversationsController =
      StreamController<List<drift.Conversation>>.broadcast();
  final Map<String, StreamController<drift.Conversation>>
  _conversationControllers = {};
  final Map<String, int> _counters = {};
  final Map<String, StreamController<int>> _counterControllers = {};
  final Map<String, Uint8List> _kv = {};
  final Map<String, StreamController<Uint8List?>> _kvControllers = {};

  int userCancelCount = 0;

  StreamController<drift.User> controllerForUser(String userId) {
    return _userControllers.putIfAbsent(
      userId,
      () => StreamController<drift.User>(
        onCancel: () {
          userCancelCount += 1;
        },
      ),
    );
  }

  void emitConversations(List<drift.Conversation> convs) {
    _conversationsController.add(convs);
  }

  @override
  Stream<drift.User> watchUser(String userId) =>
      controllerForUser(userId).stream;

  @override
  Stream<List<drift.Conversation>> watchConversations() =>
      _conversationsController.stream;

  @override
  Stream<drift.Conversation> watchConversation(String userId) {
    return _conversationControllers
        .putIfAbsent(
          userId,
          () => StreamController<drift.Conversation>.broadcast(),
        )
        .stream;
  }

  StreamController<int> _counterController(String id) {
    return _counterControllers.putIfAbsent(
      id,
      () => StreamController<int>.broadcast(),
    );
  }

  StreamController<Uint8List?> _kvController(String hexKey) {
    return _kvControllers.putIfAbsent(
      hexKey,
      () => StreamController<Uint8List?>.broadcast(),
    );
  }

  @override
  Stream<int> watchCounter(String id) {
    final stream = _counterController(id).stream;
    return Stream<int>.multi((multi) {
      multi.add(_counters[id] ?? 0);
      final sub = stream.listen(
        multi.add,
        onError: multi.addError,
        onDone: multi.close,
      );
      multi.onCancel = sub.cancel;
    });
  }

  @override
  Future<void> setCounter(String id, int value) async {
    _counters[id] = value;
    _counterControllers[id]?.add(value);
  }

  @override
  Future<void> incrementCounter(String id) async {
    await setCounter(id, (_counters[id] ?? 0) + 1);
  }

  @override
  Stream<Uint8List?> watchKV(Uint8List k) {
    final hexKey = k.join(',');
    final stream = _kvController(hexKey).stream;
    return Stream<Uint8List?>.multi((multi) {
      multi.add(_kv[hexKey]);
      final sub = stream.listen(
        multi.add,
        onError: multi.addError,
        onDone: multi.close,
      );
      multi.onCancel = sub.cancel;
    });
  }

  @override
  Future<void> setKV(Uint8List k, Uint8List v) async {
    final hexKey = k.join(',');
    _kv[hexKey] = v;
    _kvControllers[hexKey]?.add(v);
  }

  @override
  Future<void> close() async {
    for (final c in _userControllers.values) {
      await c.close();
    }
    await _conversationsController.close();
    for (final c in _conversationControllers.values) {
      await c.close();
    }
    for (final c in _counterControllers.values) {
      await c.close();
    }
    for (final c in _kvControllers.values) {
      await c.close();
    }
  }
}

void main() {
  test('userProvider auto-disposes and cancels its DB stream', () async {
    final db = _FakeAppDatabase();
    final container = ProviderContainer.test(
      overrides: [dbProvider.overrideWithValue(db)],
    );
    addTearDown(() async {
      await db.close();
    });

    final sub = container.listen(userProvider('u1'), (_, _) {});
    expect(db.userCancelCount, 0);

    sub.close();
    await Future<void>.delayed(Duration.zero);

    expect(db.userCancelCount, 1);
  });

  test('disposing conversationProvider while awaiting userProvider does not leak ProviderDisposedException', () async {
    final uncaught = <Object>[];

    await runZonedGuarded(
      () async {
        final db = _FakeAppDatabase();
        final container = ProviderContainer.test(
          overrides: [dbProvider.overrideWithValue(db)],
        );

        final sub = container.listen(conversationProvider('u1'), (_, _) {});
        await Future<void>.delayed(Duration.zero);

        // Dispose mid-load while userProvider('u1') has not emitted.
        sub.close();
        await Future<void>.delayed(Duration.zero);

        container.dispose();
        await db.close();
      },
      (error, _) {
        uncaught.add(error);
      },
    );

    expect(uncaught, isEmpty);
  });

  test('disposing conversationsProvider while awaiting userProvider does not leak ProviderDisposedException', () async {
    final uncaught = <Object>[];

    await runZonedGuarded(
      () async {
        final db = _FakeAppDatabase();
        final container = ProviderContainer.test(
          overrides: [dbProvider.overrideWithValue(db)],
        );

        final sub = container.listen(conversationsProvider, (_, _) {});
        await Future<void>.delayed(Duration.zero);

        db.emitConversations(const [
          drift.Conversation(userId: 'u1', messagesJson: '[]'),
        ]);
        await Future<void>.delayed(Duration.zero);

        // Dispose while awaiting userProvider('u1').future inside the loop.
        sub.close();
        await Future<void>.delayed(Duration.zero);

        container.dispose();
        await db.close();
      },
      (error, _) {
        uncaught.add(error);
      },
    );

    expect(uncaught, isEmpty);
  });

  test('Counter and KV notifiers survive dbProvider invalidation without LateInitializationError', () async {
    final db = _FakeAppDatabase();
    final container = ProviderContainer.test(
      overrides: [dbProvider.overrideWith((ref) => db)],
    );
    addTearDown(() async {
      await db.close();
    });

    final counterSub = container.listen(counterProvider('a'), (_, _) {});
    final kvSub = container.listen(kVProvider('k1'), (_, _) {});
    addTearDown(counterSub.close);
    addTearDown(kvSub.close);

    await container.read(counterProvider('a').notifier).increment();
    await container.read(kVProvider('k1').notifier).set('hello');

    // Force both providers to re-run build() on the existing notifier instance.
    container.invalidate(dbProvider);
    await Future<void>.delayed(Duration.zero);

    await container.read(counterProvider('a').notifier).increment();
    await container.read(kVProvider('k1').notifier).set('world');
    await Future<void>.delayed(Duration.zero);

    expect(await container.read(counterProvider('a').future), 2);
    expect(await container.read(kVProvider('k1').future), 'world');
  });
}
