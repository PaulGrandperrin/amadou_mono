import 'package:flutter/widgets.dart';

class MediaQueryPadding extends StatelessWidget {
  final Widget child;
  final double? top;
  final double? bottom;

  const MediaQueryPadding({
    super.key,
    required this.child,
    this.top,
    this.bottom
  });

  @override
  Widget build(BuildContext context) {
    final parentMediaQuery = MediaQuery.of(context);

    return MediaQuery(
      data: parentMediaQuery.copyWith(
        padding: parentMediaQuery.padding.copyWith(
          top: parentMediaQuery.padding.top + (top ?? 0),
          bottom: parentMediaQuery.padding.bottom + (bottom ?? 0),
        ),
      ),
      child: child,
    );
  }
}
