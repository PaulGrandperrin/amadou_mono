import 'dart:ui';

import 'package:flutter/material.dart';

class FrostedGlass extends StatelessWidget {
  final Widget? child;
  const FrostedGlass({super.key, this.child});

  @override
  Widget build(BuildContext context) {
    return ClipRect(
      child: BackdropFilter(
        filter: ImageFilter.blur(sigmaX: 16, sigmaY: 16),
        child: Container(
          color: Theme.of(context).colorScheme.primary.withOpacity(0.1),
          child: child,
        ),
      ),
    );
  }
}