import 'package:amadou/rust_ffi/ffi.dart' as ffi;
import 'package:flutter/foundation.dart';
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'client.g.dart';

final log = Logger('Client');

// @Riverpod(keepAlive: true) 
@riverpod
class Client extends _$Client {
  late ffi.Client _client;

  @override
  ffi.Client build() {
    // final db = ref.watch(dbProvider);

    // Future<int> cb(String name) async {
    //   await db.incrementCounter(name);
    //   final c = await db.getCounter(name);
    //   return c;
    // }

    // final dynamic? kv = await ref.watch(kVProvider("authed").future);
    // final bool authed = kv ?? false;

    log.info("building client");

    _client = kReleaseMode && false ? ffi.Client(
      host: "api.amadou.grandperrin.fr",
      port: 443,
      ssl: true,
      // cb: cb
    ) : ffi.Client(
      host: "10.42.0.4",
      port: 8080,
      ssl: false,
      // cb: cb
    );

    return _client;
  }
}

