import 'dart:math';

import 'package:material_ui/material_ui.dart';
import 'package:flutter/scheduler.dart';
import 'package:vector_math/vector_math_64.dart' hide Colors;

class SearchWidget extends StatefulWidget {
  const SearchWidget({super.key});

  @override
  State<SearchWidget> createState() => _SearchWidgetState();
}

class _SearchWidgetState extends State<SearchWidget>
    with SingleTickerProviderStateMixin {
  Vector2 cardPos = Vector2(140, 300);
  Vector2 cardSpeedVec = Vector2.zero();
  double cardAngle = 0.0;
  late final Ticker ticker;
  double time = 0.0;
  Vector2? fingerPos;
  Vector2? fingerCardOffset;
  Vector2? fingerPosDelta;
  Vector2 springAnchorPos = Vector2(0, 0);
  static const springK = 1000.0;
  static const frictionStrength = 20.0;
  bool throwing = false;

  @override
  void initState() {
    super.initState();
    ticker = createTicker(step);
    ticker.start();
  }

  @override
  void dispose() {
    ticker.dispose();
    super.dispose();
  }

  void step(Duration elapsed) {
    setState(() {});

    // compute delta time in seconds
    final t = elapsed.inMicroseconds.toDouble() / 1000000;
    final dt = min(t - time, 1.0 / 30); // slow down time if FPS drops under 30, or else the physics simulation might break down
    time = t;

    // reset position if it goes too far
    if (cardPos.x.abs() > 1000 || cardPos.y.abs() > 1000) {
      cardPos = springAnchorPos;
      cardSpeedVec = Vector2.zero();
      throwing = false;
    }

    if (fingerPos != null) {
      // if finger is on the screen
      cardPos = fingerPos! - fingerCardOffset!;
      cardSpeedVec = fingerPosDelta! / dt;
    } else {
      var cardAccelVec = Vector2.zero();
      // compute spring force
      final springVec = (springAnchorPos - cardPos);
      final springLength = springVec.length;
      final springVecNormalized = springVec.normalized();
      // if (springLength > 300) {
      //   throwing = true;
      // }
      final springForce = springK * springLength;
      final springForceVec = springVecNormalized * springForce;

      // if (!throwing || springForceVec.y < 0)
      cardAccelVec += springForceVec;

      cardSpeedVec += cardAccelVec * dt; // apply force to speed
      cardSpeedVec *= (1 - frictionStrength * dt); // apply linear friction
      cardPos += cardSpeedVec * dt; // apply speed to position

      if (cardAccelVec.length < 10) {
        // ticker.stop();
      }
    }

    cardAngle = 0.0; //Vector2(0.0, 1.0).angleTo(cardPos - springAnchorPos);
  }

  @override
  Widget build(BuildContext context) {
    springAnchorPos = Vector2(
      (MediaQuery.of(context).size.width) / 2,
      400,
    ); // TODO move up in the hierarchy

    final cardMatrix = Matrix4.identity()
      ..translateByVector2(cardPos) // translate
      ..rotateZ(cardAngle) // rotate
      ..translateByDouble(
        -300 / 2,
        -500 / 2,
        0,
        1,
      ) // change where the rotation is centered
      ;

    return Stack(
      children: [
        Transform(
          transform: cardMatrix,
          child: GestureDetector(
            onPanStart: (details) {
              setState(() {});
              fingerCardOffset = Vector2(
                details.globalPosition.dx - cardPos.x,
                details.globalPosition.dy - cardPos.y,
              );
              fingerPos = Vector2(
                details.globalPosition.dx,
                details.globalPosition.dy,
              );
              fingerPosDelta = Vector2.zero();
              if (!ticker.isActive) ticker.start();
            },
            onPanUpdate: (details) {
              setState(() {});
              fingerPos = Vector2(
                details.globalPosition.dx,
                details.globalPosition.dy,
              );
              fingerPosDelta = Vector2(details.delta.dx, details.delta.dy);
            },
            onPanEnd: (_) {
              setState(() {});
              fingerPos = fingerCardOffset = fingerPosDelta = null;
            },
            child: Container(width: 300, height: 500, color: Colors.red),
          ),
        ),
      ],
    );
  }
}
