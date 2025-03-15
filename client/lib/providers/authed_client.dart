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
    final authed = await ref.watch(kVProvider("authed").future) as bool? ?? false;
    if (!authed) {
      _client = null;
    } else {
      _client = ffi.AuthedClient(client: ref.watch(clientProvider));
    }
    return _client;
  }

  Future<void> login(String email, String password) async {
    final client = ref.read(clientProvider);
    await client.login(email: email, password: password);
    final db = ref.read(kVProvider("authed").notifier);
    await db.set(true);
  }

  Future<void> signup(String email, String password) async {
    final client = ref.read(clientProvider);
    await client.signup(email: email, password: password);
    final db = ref.read(kVProvider("authed").notifier);
    await db.set(true);
  }


  Future<void> logout() async {
    await ref.read(kVProvider("authed").notifier).set(false);
  }
}