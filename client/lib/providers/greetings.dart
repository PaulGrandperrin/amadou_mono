import 'package:amadou/providers/authed_client.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'greetings.g.dart';

final log = Logger('Greetings');

// @Riverpod(keepAlive: true) 
@riverpod
Future<String> greetings(Ref ref, String n) async {
  final c = await ref.watch(authedClientProvider.future);
  return await c!.greet(name: n);
}