
import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';
import 'package:flutter_hooks/flutter_hooks.dart';

class MyCupertinoApp extends StatelessWidget {
  const MyCupertinoApp({super.key});

  @override
  Widget build(BuildContext context) {
    return CupertinoApp(
      title: 'Test',
      theme: const CupertinoThemeData(
        brightness: Brightness.light,
        primaryColor: Color.fromARGB(255, 153, 17, 184),
        scaffoldBackgroundColor: Colors.white,
      ),
      home: CupertinoTabScaffold(
        tabBar: CupertinoTabBar(
          backgroundColor: Colors.transparent,
          items: const [
            BottomNavigationBarItem(icon: Icon(CupertinoIcons.home), label: 'Home'),
            BottomNavigationBarItem(icon: Icon(CupertinoIcons.search), label: 'Search'),
            BottomNavigationBarItem(icon: Icon(CupertinoIcons.settings), label: 'Settings'),
          ],
        ),
        tabBuilder: (context, index) {
          return CupertinoTabView(
            builder: (context) {
              return CupertinoPageScaffold(
                navigationBar: CupertinoNavigationBar(
                  backgroundColor: const Color.fromARGB(96, 255, 0, 0),
                  middle: Text('Tab $index'),
                ),
                child: Center(
                  child: CupertinoButton(
                    child: const Text('Next Page'),
                    onPressed: () { 
                      Navigator.of(context, rootNavigator: false).push(
                        CupertinoPageRoute<void>(
                          builder: (context) {
                            return MyCupertinoPage(index: index);
                          }
                        )
                      );
                    },
                  )
                ),
              );
            }
          );
        }
      )
    );
  }
}


class MyCupertinoPage extends HookWidget {
  final int index;
  const MyCupertinoPage({super.key, required this.index});

  @override
  Widget build(BuildContext context) {
    // final sliverNavigationBarKey = useState(GlobalKey<State<StatefulWidget>>());

    return CupertinoPageScaffold(
      // navigationBar: CupertinoNavigationBar(
      //   backgroundColor: CupertinoColors.transparent,
      //   middle: Text('Page 2 of tab $index'),
      //   previousPageTitle: 'Tab $index',
      // ),
      child: CupertinoScrollbar(
        // sliverNavigationBarKey: sliverNavigationBarKey, // https://github.com/flutter/flutter/issues/107322#issuecomment-2311085428
        child: CustomScrollView(
          physics: const BouncingScrollPhysics(
            parent: AlwaysScrollableScrollPhysics(),
          ),
          slivers: [
            CupertinoSliverNavigationBar(
              // key: sliverNavigationBarKey.value,
              largeTitle: const Text('Scroll down'),
              backgroundColor: const Color.fromARGB(142, 33, 10, 209),
              middle: Text('Page 2 of tab $index'),
              previousPageTitle: 'Tab $index',
              // stretch: true,
            ),
            CupertinoSliverRefreshControl(
              onRefresh: () async {
                await Future<void>.delayed(
                  const Duration(milliseconds: 1000),
                );
              },
            ),
            // SliverSafeArea(
              // sliver: SliverList.list(
              SliverList.list(
                children: [
                  const SizedBox(height: 20),
                  Row(
                    mainAxisAlignment: MainAxisAlignment.center,
                    children: [
                      CupertinoButton.filled(
                        child: const Text('Back'),
                        onPressed: () {
                          Navigator.of(context).pop();
                        },
                      ),
                    ],
                  ),
                  const SizedBox(height: 20),
                  CupertinoButton.filled(
                    child: Text("Alert"),
                    onPressed: () {
                      showCupertinoDialog<void>(
                        context: context,
                        builder: (context) {
                          return CupertinoAlertDialog(
                            title: const Text('Alert'),
                            content: const Text('Hello, World!'),
                            actions: [
                              CupertinoDialogAction(
                                child: const Text('Cancel'),
                                onPressed: () {
                                  Navigator.of(context).pop();
                                },
                              ),
                              CupertinoDialogAction(
                                isDefaultAction: true,
                                onPressed: () {
                                  Navigator.of(context).pop();
                                },
                                child: const Text('OK'),
                              ),
                            ],
                          );
                        }
                      );
                    },
                  ),
                  const SizedBox(height: 20),
                  CupertinoButton.filled(
                    child: const Text("Alert"),
                    onPressed: () {
                      showCupertinoModalPopup<void>(context: context, builder: (context) =>
                        CupertinoActionSheet(
                          title: const Text('Action Sheet'),
                          message: const Text('Hello, World!'),
                          actions: [
                            CupertinoActionSheetAction(
                              isDestructiveAction: true,
                              child: const Text('Delete'),
                              onPressed: () {
                                Navigator.of(context).pop();
                              },
                            ),
                            CupertinoActionSheetAction(
                              isDefaultAction: true,
                              child: const Text('OK'),
                              onPressed: () {
                                Navigator.of(context).pop();
                              },
                            ),
                          ],
                          cancelButton: CupertinoActionSheetAction(
                            child: const Text('Cancel'),
                            onPressed: () {
                              Navigator.of(context).pop();
                            },
                          ),
                        ),
                      );
                    },
                  ), ...List.generate(100, (index) {
                    return CupertinoListTile(
                      title: Text('Item $index'),
                      onTap: () {
                      },
                    );
                  }),
                ],
              ),
          ],
        )
      )
    );
  }
}