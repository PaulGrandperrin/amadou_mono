import 'package:flutter/widgets.dart';

class MediaQueryPadding extends StatelessWidget {
  final Widget child;
  final double top;
  final double bottom;

  const MediaQueryPadding({
    super.key,
    required this.child,
    required this.top,
    required this.bottom
  });

  @override
  Widget build(BuildContext context) {
    final parentMediaQuery = MediaQuery.of(context);

    return MediaQuery(
      data: parentMediaQuery.copyWith(
        padding: parentMediaQuery.padding.copyWith(
          top: parentMediaQuery.padding.top + top,
          bottom: parentMediaQuery.padding.bottom + bottom,
        ),
      ),
      child: child,
    );
  }
}
