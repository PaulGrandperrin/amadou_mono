import 'dart:ui';

import 'package:material_ui/material_ui.dart';

const double sigmaX = 32;
const double sigmaY = 32;
const double opacity = 0.1;
const TileMode tileMode = TileMode.clamp;

Decoration defaultDecoration(BuildContext context) => BoxDecoration(
  gradient: LinearGradient(
    begin: Alignment.centerLeft,
    end: Alignment.centerRight,
    colors: [
      Theme.of(context).colorScheme.primary.withValues(alpha: opacity),
      Theme.of(context).colorScheme.secondary.withValues(alpha: opacity),
    ],
  ),
);

class RoundedDownClip extends CustomClipper<Path> {
  final double radius;

  RoundedDownClip({super.reclip, required this.radius});

  @override
  Path getClip(Size size) {
    final p =
        Path() // starts at top left
          ..lineTo(0, size.height) // bottom left
          ..quadraticBezierTo(
            0,
            size.height - radius,
            radius,
            size.height - radius,
          )
          ..lineTo(size.width - radius, size.height - radius)
          ..quadraticBezierTo(
            size.width,
            size.height - radius,
            size.width,
            size.height,
          )
          ..lineTo(size.width, 0); // top right
    return p;
  }

  @override
  bool shouldReclip(covariant CustomClipper<Path> oldClipper) => false;
}

class RoundedUpClip extends CustomClipper<Path> {
  final double radius;

  RoundedUpClip({super.reclip, required this.radius});

  @override
  Path getClip(Size size) {
    final p =
        Path() // starts at top left
          ..lineTo(0, size.height) // bottom left
          ..lineTo(size.width, size.height) // bottom right
          ..lineTo(size.width, 0) // top right
          ..quadraticBezierTo(size.width, radius, size.width - radius, radius)
          ..lineTo(radius, radius)
          ..quadraticBezierTo(0, radius, 0, 0);
    return p;
  }

  @override
  bool shouldReclip(covariant CustomClipper<Path> oldClipper) => false;
}

class FrostedGlass extends StatelessWidget {
  final Widget? child;
  final EdgeInsetsGeometry? margin;
  final Decoration? decoration;
  const FrostedGlass({super.key, this.child, this.margin, this.decoration});

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: margin,
      child: ClipRect(
        child: BackdropFilter(
          filter: ImageFilter.blur(
            sigmaX: sigmaX,
            sigmaY: sigmaY,
            tileMode: tileMode,
          ),
          child: Container(
            decoration: decoration ?? defaultDecoration(context),
            child: child,
          ),
        ),
      ),
    );
  }
}

class FrostedGlassRounded extends StatelessWidget {
  final Widget? child;
  final BorderRadius borderRadius;
  final EdgeInsetsGeometry? margin;
  final Decoration? decoration;
  const FrostedGlassRounded({
    super.key,
    this.child,
    required this.borderRadius,
    this.margin,
    this.decoration,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: margin,
      child: ClipRRect(
        borderRadius: borderRadius,
        child: BackdropFilter(
          filter: ImageFilter.blur(
            sigmaX: sigmaX,
            sigmaY: sigmaY,
            tileMode: tileMode,
          ),
          child: Container(
            decoration: decoration ?? defaultDecoration(context),
            child: child,
          ),
        ),
      ),
    );
  }
}

class FrostedGlassRoundedDown extends StatelessWidget {
  final double radius;
  final Widget? child;
  final EdgeInsetsGeometry? margin;
  final Decoration? decoration;
  const FrostedGlassRoundedDown({
    super.key,
    this.child,
    required this.radius,
    this.margin,
    this.decoration,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: margin,
      child: ClipPath(
        clipper: RoundedDownClip(radius: radius),
        child: BackdropFilter(
          filter: ImageFilter.blur(
            sigmaX: sigmaX,
            sigmaY: sigmaY,
            tileMode: tileMode,
          ),
          child: Container(
            decoration: decoration ?? defaultDecoration(context),
            child: child,
          ),
        ),
      ),
    );
  }
}

class FrostedGlassRoundedUp extends StatelessWidget {
  final double radius;
  final Widget? child;
  final EdgeInsetsGeometry? margin;
  final Decoration? decoration;
  const FrostedGlassRoundedUp({
    super.key,
    this.child,
    required this.radius,
    this.margin,
    this.decoration,
  });

  @override
  Widget build(BuildContext context) {
    return Container(
      margin: margin,
      child: ClipPath(
        clipper: RoundedUpClip(radius: radius),
        child: BackdropFilter(
          filter: ImageFilter.blur(
            sigmaX: sigmaX,
            sigmaY: sigmaY,
            tileMode: tileMode,
          ),
          child: Container(
            decoration: decoration ?? defaultDecoration(context),
            child: child,
          ),
        ),
      ),
    );
  }
}
