import 'package:amadou/rust_ffi/ffi.dart';
import 'package:flutter/foundation.dart';
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'client.g.dart';

final log = Logger('Client');

@Riverpod(keepAlive: false)
@riverpod
class Client extends _$Client {
  late FfiClient _client;

  @override
  Future<FfiClient> build() async {
    // final db = ref.watch(dbProvider);

    // Future<int> cb(String name) async {
    //   await db.incrementCounter(name);
    //   final c = await db.getCounter(name);
    //   return c;
    // }

    // final dynamic? kv = await ref.watch(kVProvider("authed").future);
    // final bool authed = kv ?? false;

    log.info("building client");

    _client = await (kReleaseMode
        ? FfiClient.newInstance(
            host: "api.amadou.grandperrin.fr",
            port: 443,
            ssl: true,
            // cb: cb
          )
        : FfiClient.newInstance(
            host: "10.42.0.9",
            port: 8080,
            ssl: false,
            // cb: cb
          ));

    return _client;
  }
}
