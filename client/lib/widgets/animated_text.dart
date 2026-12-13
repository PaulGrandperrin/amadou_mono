import 'package:flutter/widgets.dart';
import 'package:morphing_text/morphing_text.dart';

// TODO: fork the "morphing_text" to:
// - use RenderBox instead of CustomPainter so that the widget can compute its own size
// - fix position offset of rendered text
// - honor missing text style properties, like textScaler

class AnimatedText extends StatefulWidget {
  final String text;
  final Duration duration;
  final double yDisplace;
  final TextStyle? textStyle;
  final Curve fadeInCurve;
  final Curve progressCurve;

  const AnimatedText(
    this.text, {
      super.key,
      this.duration = const Duration(seconds: 1),
      this.yDisplace = 0.5,
      this.textStyle,
      this.fadeInCurve = Curves.easeInOut,
      this.progressCurve = Curves.easeInOut,
    }
  );

  @override
  State<AnimatedText> createState() => _AnimatedTextState();
}

class _AnimatedTextState extends State<AnimatedText> with SingleTickerProviderStateMixin {
  late AnimationController _controller;
  late Animation<double> _fadeIn, _fadeOut, _progress;

  @override
  void initState() {
    super.initState();

    _controller = AnimationController(
      duration: widget.duration,
      vsync: this,
    );

    _controller.addListener((){
      setState(() {}); // trigger a rebuild
    });

    _controller.value = 1.0; // initialize in a finished state

    _fadeIn = _controller.drive(CurveTween(curve: widget.fadeInCurve));
    _fadeOut = _controller.drive(
      CurveTween(curve: widget.fadeInCurve).chain(
        Tween<double>(begin: 1.0, end: 0.0),
      ),
    );
    _progress = _controller.drive(CurveTween(curve: widget.progressCurve));
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  void didUpdateWidget(AnimatedText oldWidget) {
    super.didUpdateWidget(oldWidget);
    _controller.reset();
    _controller.forward();
  }
  
  @override
  Widget build(BuildContext context) {
    return CustomMorphingText( // also see "animated_text" package
      morphingText: CustomEvaporateMorphingText(
        text: widget.text,
        textStyle: DefaultTextStyle.of(context).style.merge(widget.textStyle),
        progress: _progress.value,
        fadeInProgress: _fadeIn.value,
        fadeOutProgress: _fadeOut.value,
        yDisplace: widget.yDisplace,
      ),
    );
  }
}