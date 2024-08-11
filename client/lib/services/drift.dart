import 'package:drift/drift.dart';
import 'package:drift_flutter/drift_flutter.dart';
import 'package:flutter/foundation.dart';

part 'drift.g.dart';

class Counters extends Table {
  // IntColumn get id => integer().autoIncrement()();
  TextColumn get id => text()();
  IntColumn get value => integer()();

  @override
  Set<Column> get primaryKey => {id};
}

class Conversations extends Table {
  TextColumn get userId => text()();
  TextColumn get messagesJson => text()();

  @override
  Set<Column> get primaryKey => {userId};
}

class Users extends Table {
  TextColumn get id => text()();
  TextColumn get name => text()();

  @override
  Set<Column> get primaryKey => {id};
}


@DriftDatabase(tables: [Counters, Conversations, Users])
class AppDatabase extends _$AppDatabase {
  AppDatabase(): super(driftDatabase(name: 'amadou', web: DriftWebOptions(
    sqlite3Wasm: Uri.parse('sqlite3.wasm'),
    driftWorker: Uri.parse('drift_worker.js'),
    onResult: (result) {
      if (result.missingFeatures.isNotEmpty) {
        debugPrint(
          'Using ${result.chosenImplementation} due to unsupported '
          'browser features: ${result.missingFeatures}');
      }
    },
  )));

  @override
  int get schemaVersion => 1;

  @override
  MigrationStrategy get migration {
    return MigrationStrategy(
      onCreate: (m) async {
        await m.createAll(); // create all tables

        await into(counters).insert(const Counter(id: "a", value: 111));

        await batch((batch) {
          const messages1 = """[
              {"text": "Hello", "isFromMe": false},
              {"text": "World", "isFromMe": true},
              {"text": "Hello", "isFromMe": false},
              {"text": "World", "isFromMe": true},
              {"text": "Hello", "isFromMe": false},
              {"text": "World", "isFromMe": true},
              {"text": "Hello", "isFromMe": false},
              {"text": "World", "isFromMe": true},
              {"text": "Hello", "isFromMe": false},
              {"text": "World", "isFromMe": true},
              {"text": "Hello", "isFromMe": false},
              {"text": "World", "isFromMe": true},
              {"text": "Hello", "isFromMe": false},
              {"text": "Hello", "isFromMe": false},
              {"text": "Hello", "isFromMe": false},
              {"text": "Hello", "isFromMe": false},
              {"text": "Hello", "isFromMe": false},
              {"text": "Hello", "isFromMe": false},
              {"text": "Hello", "isFromMe": false},
              {"text": "Hello", "isFromMe": false},
              {"text": "World", "isFromMe": true},
              {"text": "World", "isFromMe": true},
              {"text": "World", "isFromMe": true},
              {"text": "World", "isFromMe": true},
              {"text": "World", "isFromMe": true},
              {"text": "World", "isFromMe": true},
              {"text": "World", "isFromMe": true},
              {"text": "World", "isFromMe": true}
            ]""";
          const messages2 = '[{"text": "Caca", "isFromMe": true}, {"text": "Pipi", "isFromMe": false}]';
          batch.insertAll(conversations, [
            const Conversation(userId: "1", messagesJson: messages1),
            const Conversation(userId: "2", messagesJson: messages2),
            const Conversation(userId: "3", messagesJson: messages1),
            const Conversation(userId: "4", messagesJson: messages2),
            const Conversation(userId: "5", messagesJson: messages1),
            const Conversation(userId: "6", messagesJson: messages2),
            const Conversation(userId: "7", messagesJson: messages1),
            const Conversation(userId: "8", messagesJson: messages2),
            const Conversation(userId: "9", messagesJson: messages1),
            const Conversation(userId: "10", messagesJson: messages2),
            const Conversation(userId: "11", messagesJson: messages1),
            const Conversation(userId: "12", messagesJson: messages2),
            const Conversation(userId: "13", messagesJson: messages1),
            const Conversation(userId: "14", messagesJson: messages2),
            const Conversation(userId: "15", messagesJson: messages1),
            const Conversation(userId: "16", messagesJson: messages2),
          ]);
        });

        await batch((batch) {
          batch.insertAll(users, [
            const User (id: "1", name: "Marie"),
            const User (id: "2", name: "Sarah"),
            const User (id: "3", name: "Alice"),
            const User (id: "4", name: "Anna"),
            const User (id: "5", name: "Julie"),
            const User (id: "6", name: "Sophie"),
            const User (id: "7", name: "Emma"),
            const User (id: "8", name: "Laura"),
            const User (id: "9", name: "Léa"),
            const User (id: "10", name: "Camille"),
            const User (id: "11", name: "Manon"),
            const User (id: "12", name: "Chloé"),
            const User (id: "13", name: "Océane"),
            const User (id: "14", name: "Lucie"),
            const User (id: "15", name: "Marine"),
            const User (id: "16", name: "Lola"),
            
          ]);
        });
      }
    );
  }

  // // Already defined as a riverpod provider
  // static final StateProvider<AppDatabase> provider = StateProvider((ref) {
  //   final database = AppDatabase();
  //   ref.onDispose(database.close);

  //   return database;
  // });


  Future<int> getCounter(String id) {
    debugPrint('getCounter');
    return (select(counters)..where((c) => c.id.equals(id))).getSingleOrNull().then((c) => c?.value ?? 0);
  }

  Stream<int> watchCounter(String id) {
    debugPrint('watchCounter');
    return (select(counters)..where((c) => c.id.equals(id))).watchSingleOrNull().map((c) => c?.value ?? 0);
  }

  Future<void> incrementCounter(String id) async {
    debugPrint('incrementCounter');
    final currentValue = await getCounter(id);
    into(counters).insertOnConflictUpdate(CountersCompanion(id: Value(id), value: Value(currentValue + 1)));
  }

  Future<void> setCounter(String id, int value) async {
    debugPrint('setCounter');
    into(counters).insertOnConflictUpdate(CountersCompanion(id: Value(id), value: Value(value)));
  }

  Stream<List<Conversation>> watchConversations() {
    debugPrint('watchConversations');
    return select(conversations).watch();
  }

  Stream<Conversation> watchConversation(String userId) {
    debugPrint('watchConversation');
    return (select(conversations)..where((c) => c.userId.equals(userId))).watchSingle();
  }

  Stream<User> watchUser(String userId) {
    debugPrint('watchUser');
    return (select(users)..where((c) => c.id.equals(userId))).watchSingle();
  }

}
