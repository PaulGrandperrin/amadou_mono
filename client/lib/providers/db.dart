import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../services/drift.dart';

part 'db.g.dart';

@Riverpod(keepAlive: true)
AppDatabase db(DbRef ref) {
  final database = AppDatabase();
  ref.onDispose(() {
    database.close();
  });
  return database;
}
