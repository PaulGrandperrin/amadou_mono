import 'dart:typed_data';

import 'package:amadou/providers/client.dart';
import 'package:amadou/providers/kv.dart';
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';
import 'package:amadou/rust_ffi/ffi.dart';

part 'authed_client.g.dart';

final log = Logger('AuthedClient');

@Riverpod(keepAlive: false)
@riverpod
class AuthedClient extends _$AuthedClient {
  late FfiAuthedClient? _client;

  @override
  Future<FfiAuthedClient?> build() async {
    log.info("building authed client");

    final packedState = await ref.watch(
      kVNullityChangeProvider("auth_state").future,
    ) as Uint8List?; // We only want to rebuild when the nullity of the session token changes, not when the session token changes
    if (packedState == null) {
      _client = null;
    } else {
      _client = FfiAuthedClient(
        client: await ref.watch(clientProvider.future),
        packedState: packedState,
      );
    }

    return _client;
  }

  Future<void> login(String email, String password) async {
    final client = await ref.read(clientProvider.future);
    final authedClient = await client.login(email: email, password: password);
    final authState = authedClient.getPackedState();
    await ref.read(kVProvider("auth_state").notifier).set(authState);
  }

  Future<void> signup(String email, String password) async {
    final client = await ref.read(clientProvider.future);
    final authedClient = await client.signup(email: email, password: password);
    final authState = authedClient.getPackedState();
    await ref.read(kVProvider("auth_state").notifier).set(authState);
  }

  Future<void> updateCredentials(String email, String password) async {
    final authedClient = await future;
    await authedClient?.updateCredentials(
      email: email,
      password: password,
    ); // TODO handle error
    final authState = authedClient?.getPackedState(); // TODO handle error
    await ref.read(kVProvider("auth_state").notifier).set(authState);
  }

  Future<void> logout() async {
    await ref.read(kVProvider("auth_state").notifier).set(null);
  }
}
