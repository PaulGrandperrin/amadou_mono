import 'package:flutter/foundation.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

import '../services/drift.dart';

part 'db.g.dart';

@Riverpod(keepAlive: true)
AppDatabase db(DbRef ref) {
  final database = AppDatabase();
  ref.onDispose(() {
    debugPrint('Closing database');
    database.close();
  });
  return database;
}
