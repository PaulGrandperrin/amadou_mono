import 'package:amadou/providers/authed_client.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:logging/logging.dart';
import 'package:riverpod_annotation/riverpod_annotation.dart';

part 'email.g.dart';

final log = Logger('Email');

@Riverpod(keepAlive: false) 
Future<String> email(Ref ref) async {
  final c = await ref.watch(authedClientProvider.future);
  return await c!.getEmail();
}