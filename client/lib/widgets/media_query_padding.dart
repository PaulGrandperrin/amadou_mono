import 'package:flutter/widgets.dart';

class MediaQueryPadding extends StatelessWidget {
  final Widget child;
  final double? top;
  final double? bottom;
  final bool addValues;

  const MediaQueryPadding({
    required this.child,
    super.key,
    this.top,
    this.bottom,
    this.addValues = false,
  });

  @override
  Widget build(BuildContext context) {
    final parentMediaQuery = MediaQuery.of(context);

    return MediaQuery(
      data: parentMediaQuery.copyWith(
        padding: parentMediaQuery.padding.copyWith(
          top: (addValues ? parentMediaQuery.padding.top : 0) + (top ?? 0),
          bottom:
              (addValues ? parentMediaQuery.padding.bottom : 0) + (bottom ?? 0),
        ),
      ),
      child: child,
    );
  }
}
