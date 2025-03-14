import 'package:drift/drift.dart';
import 'package:drift_flutter/drift_flutter.dart';
import 'package:flutter/foundation.dart';
import 'package:logging/logging.dart';

part 'drift.g.dart';

final log = Logger('Drift');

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

class KV extends Table {
  BlobColumn get k => blob()();
  BlobColumn get v => blob()();

  @override
  Set<Column> get primaryKey => {k};
}


@DriftDatabase(tables: [Counters, Conversations, Users, KV])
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
  int get schemaVersion => 3;

  @override
  MigrationStrategy get migration {
    return MigrationStrategy(
      onUpgrade: (m, from, to) async {
        await m.createAll(); // create all tables
      },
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

          final conversationDataList = List.generate(115, (index) {
            final userId = (index + 1).toString();
            final messagesJson = index % 2 == 0 ? messages1 : messages2;
            return Conversation(userId: userId, messagesJson: messagesJson);
          });

          batch.insertAll(conversations, conversationDataList);
        });

        await batch((batch) {
          batch.insertAll(users, [
            // const User (id: "1", name: "Marie"),
            // const User (id: "2", name: "Sarah"),
            // const User (id: "3", name: "Alice"),
            // const User (id: "4", name: "Anna"),
            // const User (id: "5", name: "Julie"),
            // const User (id: "6", name: "Sophie"),
            // const User (id: "7", name: "Emma"),
            // const User (id: "8", name: "Laura"),
            // const User (id: "9", name: "Léa"),
            // const User (id: "10", name: "Camille"),
            // const User (id: "11", name: "Manon"),
            // const User (id: "12", name: "Chloé"),
            // const User (id: "13", name: "Océane"),
            // const User (id: "14", name: "Lucie"),
            // const User (id: "15", name: "Marine"),
            // const User (id: "16", name: "Lola"),
            // const User (id: "17", name: "Clara"),
            // const User (id: "18", name: "Laurine"),
            // const User (id: "19", name: "Laurène"),
            // const User (id: "20", name: "Laurie"),
            // const User (id: "21", name: "Lauriane"),
            // const User (id: "22", name: "Lauranne"),
            // const User (id: "23", name: "Charlotte"),
            // const User (id: "24", name: "Laurie-Anne"),
            // const User (id: "25", name: "Juliette"),
            // const User (id: "26", name: "Lou"),
            // const User (id: "27", name: "Léna"),
            // const User (id: "28", name: "Aude"),
            // const User (id: "29", name: "Jeanne"),
            // const User (id: "30", name: "Véronique"),
            // const User (id: "31", name: "Marie-Anne"),
            // const User (id: "32", name: "Marie-Laure"),
            // const User (id: "33", name: "Marie-Pierre"),
            // const User (id: "34", name: "Marie-Christine"),
            // const User (id: "35", name: "Marie-Claire"),
            // const User (id: "36", name: "Marie-Hélène"),
            // const User (id: "37", name: "Marie-Thérèse"),
            // const User (id: "38", name: "Marie-José"),
            // const User (id: "39", name: "Marie-Louise"),
            // const User (id: "40", name: "Marie-France"),
            // const User (id: "41", name: "Marie-Cécile"),
            // const User (id: "42", name: "Marie-Ève"),
            // const User (id: "43", name: "Anastasia"),
            // const User (id: "44", name: "Ursula"),
            // const User (id: "45", name: "Aurélie"),
            // const User (id: "46", name: "Aurélia"),
            // const User (id: "47", name: "Aurélie-Anne"),
            // const User (id: "48", name: "Aurélie-Laure"),
            // const User (id: "49", name: "Karine"),
            // const User (id: "50", name: "Catherine"),
            // const User (id: "51", name: "Cathy"),
            // const User (id: "52", name: "Cathie"),
            // const User (id: "53", name: "Cathia"),
            // const User (id: "54", name: "Christine"),
            // const User (id: "55", name: "Christiane"),
            // const User (id: "56", name: "Christelle"),
            // const User (id: "57", name: "Raphaëlle"),
            // const User (id: "58", name: "Raphaëlla"),
            // const User (id: "59", name: "Raphaëlle-Anne"),
            // const User (id: "60", name: "Thérèse"),
            // const User (id: "61", name: "Thérèse-Marie"),
            // const User (id: "62", name: "Tamara"),
            // const User (id: "63", name: "Tatiana"),
            // const User (id: "64", name: "Yasmine"),
            // const User (id: "65", name: "Yasmina"),
            // const User (id: "66", name: "Yvonne"),
            // const User (id: "67", name: "Yvette"),
            // const User (id: "68", name: "Odile"),
            // const User (id: "69", name: "Odette"),
            // const User (id: "70", name: "Ophélie"),
            // const User (id: "71", name: "Océane"),
            // const User (id: "72", name: "Olivie"),
            // const User (id: "73", name: "Olivia"),
            // const User (id: "74", name: "Paméla"),
            // const User (id: "75", name: "Paola"),
            // const User (id: "76", name: "Paule"),
            // const User (id: "77", name: "Pauline"),
            // const User (id: "78", name: "Pénélope"),
            // const User (id: "79", name: "Perrine"),
            // const User (id: "80", name: "Pascale"),
            // const User (id: "81", name: "Patricia"),
            // const User (id: "82", name: "Amandine"),
            // const User (id: "83", name: "Sylvie"),
            // const User (id: "84", name: "Sylviane"),
            // const User (id: "85", name: "Selma"),
            // const User (id: "86", name: "Séverine"),
            // const User (id: "87", name: "Diane"),
            // const User (id: "88", name: "Diana"),
            // const User (id: "89", name: "Dina"),
            // const User (id: "90", name: "Fanny"),
            // const User (id: "91", name: "Flavie"),
            // const User (id: "92", name: "Flore"),
            // const User (id: "93", name: "Florence"),
            // const User (id: "94", name: "Floriane"),
            // const User (id: "95", name: "Fleur"),
            // const User (id: "96", name: "Flora"),
            // const User (id: "97", name: "Fiona"),
            // const User (id: "98", name: "Géraldine"),
            // const User (id: "99", name: "Gisèle"),
            // const User (id: "100", name: "Gladys"),
            // const User (id: "101", name: "Gloria"),
            // const User (id: "102", name: "Graziella"),
            // const User (id: "103", name: "Hélène"),
            // const User (id: "104", name: "Héloïse"),
            // const User (id: "105", name: "Hortense"),
            // const User (id: "106", name: "Huguette"),
            // const User (id: "107", name: "Inès"),
            // const User (id: "108", name: "Isabelle"),
            // const User (id: "109", name: "Isadora"),
            // const User (id: "110", name: "Zoé"),
            // const User (id: "111", name: "Xénia"),
            // const User (id: "112", name: "Béatrice"),
            // const User (id: "113", name: "Bérénice"),
            // const User (id: "114", name: "Bérengère"),
            // const User (id: "115", name: "Nathalie"),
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
    log.info('getCounter');
    return (select(counters)..where((c) => c.id.equals(id))).getSingleOrNull().then((c) => c?.value ?? 0);
  }

  Stream<int> watchCounter(String id) {
    log.info('watchCounter');
    return (select(counters)..where((c) => c.id.equals(id))).watchSingleOrNull().map((c) => c?.value ?? 0);
  }

  Future<void> incrementCounter(String id) async {
    log.info('incrementCounter');
    final currentValue = await getCounter(id);
    into(counters).insertOnConflictUpdate(CountersCompanion(id: Value(id), value: Value(currentValue + 1)));
  }

  Future<void> setCounter(String id, int value) async {
    log.info('setCounter');
    into(counters).insertOnConflictUpdate(CountersCompanion(id: Value(id), value: Value(value)));
  }

  Stream<List<Conversation>> watchConversations() {
    log.info('watchConversations');
    return (select(conversations)..orderBy([(t) => OrderingTerm(expression: t.userId)])).watch();
  }

  Stream<Conversation> watchConversation(String userId) {
    log.info('watchConversation');
    return (select(conversations)..where((c) => c.userId.equals(userId))).watchSingle();
  }

  Future<void> addConversation(Conversation conversation) {
    log.info('addConversation');
    return into(conversations).insertOnConflictUpdate(conversation);
  }

  Stream<User> watchUser(String userId) {
    log.info('watchUser');
    return (select(users)..where((c) => c.id.equals(userId))).watchSingle();
  }

  Future<void> addUser(User user) {
    log.info('addUser');
    return into(users).insertOnConflictUpdate(user);
  }

  Stream<Uint8List?> watchKV(Uint8List k) {
    log.info('watchKV');
    return (select(kv)..where((c) => c.k.equals(k))).watchSingleOrNull().map((c) => c?.v);
  }

  Future<void> setKV(Uint8List k, Uint8List v) async {
    log.info('setKV: $v');
    into(kv).insertOnConflictUpdate(KVCompanion(k: Value(k), v: Value(v)));
  }
}
