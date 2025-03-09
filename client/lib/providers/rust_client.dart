// import 'package:amadou/providers/db.dart';
import 'package:amadou/rust_ffi/ffi.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'rust_client.g.dart';

@Riverpod(keepAlive: true)
FfiApiClient ffiApiClient(Ref ref) {
  // final db = ref.watch(dbProvider);

  // Future<int> cb(String name) async {
  //   await db.incrementCounter(name);
  //   final c = await db.getCounter(name);
  //   return c;
  // }

  final client = kReleaseMode ? FfiApiClient(
    host: "api.amadou.grandperrin.fr",
    port: 443,
    ssl: true,
    // cb: cb
  ) : FfiApiClient(
    host: "10.42.0.4",
    port: 8080,
    ssl: false,
    // cb: cb
  );

  ref.onDispose(() {
    client.dispose();
  });
  return client;
}
