import 'dart:typed_data';

import 'package:amadou/providers/client.dart';
import 'package:amadou/providers/kv.dart';
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:amadou/rust_ffi/ffi.dart' as ffi;

part 'authed_client.g.dart';

final log = Logger('AuthedClient');

@Riverpod(keepAlive: false) 
@riverpod
class AuthedClient extends _$AuthedClient {
  late ffi.AuthedClient? _client;

  @override
  Future<ffi.AuthedClient?> build() async {
    log.info("building authed client");

    final sessionToken = await ref.watch(kVNullityChangeProvider("session_token").future) as Uint8List?; // We only want to rebuild when the nullity of the session token changes, not when the session token changes
    if (sessionToken == null) {
      _client = null;
    } else {
      _client = ffi.AuthedClient(sessionToken: sessionToken, client: ref.watch(clientProvider));
    }

    return _client;
  }

  Future<void> login(String email, String password) async {
    final client = ref.read(clientProvider);
    final sessionToken = await client.login(email: email, password: password);
    await ref.read(kVProvider("session_token").notifier).set(sessionToken);
  }

  Future<void> signup(String email, String password) async {
    final client = ref.read(clientProvider);
    final sessionToken = await client.signup(email: email, password: password);
    await ref.read(kVProvider("session_token").notifier).set(sessionToken);
  }

  Future<void> updateCredentials(String email, String password) async {
    final authedClient = await future;
    final sessionToken = await authedClient?.updateCredentials(email: email, password: password); // TODO handle error
    await ref.read(kVProvider("session_token").notifier).set(sessionToken);
  }

  Future<void> logout() async {
    await ref.read(kVProvider("session_token").notifier).set(null);
  }
}