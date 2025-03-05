import 'package:amadou/providers/kv.dart';
import 'package:amadou/widgets/media_query_padding.dart';
import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';
import 'package:hooks_riverpod/hooks_riverpod.dart';
import 'package:logging/logging.dart';

final log = Logger('Login');

class Login extends HookConsumerWidget {
  const Login({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {

    return Scaffold(
      body: MediaQueryPadding(
        child: Center(
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              ElevatedButton(
                onPressed: () async {
                  log.info("Login button pressed");
                  ref.read(kVProvider("isLoggedIn").notifier).set(true);
                },
                child: const Text("Login"),
              ),
              ElevatedButton(
                onPressed: () async {
                  log.info("Sign Up button pressed");
                  GoRouter.of(context).go("/signup");
                },
                child: const Text("Sign Up"),
              ),
            ],
          ),
        ),
      ),
    );
  }
} 