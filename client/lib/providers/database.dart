import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../services/database.dart';

part 'database.g.dart';

@riverpod
AppDatabase db(DbRef ref) {
  final database = AppDatabase();
  ref.onDispose(() => database.close());

  return database;
}

@riverpod
class Counter extends _$Counter {
  late final String _id;

  @override
  Stream<int> build(String id) {
    _id = id;
    final db = ref.watch(dbProvider);
    return db.watchCounter(id);
  }

  Future<void> increment() async {
    final db = ref.read(dbProvider);
    await db.incrementCounter(_id);
  }

  Future<void> set(int value) async {
    final db = ref.read(dbProvider);
    await db.setCounter(_id, value);
  }
}

@riverpod
class ConversationList extends _$ConversationList {

  @override
  Future<List<String>> build() async {
    // return an mockup conversation list
    return [
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
      'Conversation 1',
      'Conversation 2',
      'Conversation 3',
    ];
  }

}

@riverpod
class Conversation extends _$Conversation {

  @override
  Future<List<String>> build() async {
    // return an mockup conversation list
    return [
      "hey",
      "yo\ndsadas\ndsada"
    ];
  }

}