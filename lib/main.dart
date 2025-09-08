import 'package:flutter/material.dart';
import 'package:non_opaque_trait_impl/src/rust/api/simple.dart';
import 'package:non_opaque_trait_impl/src/rust/frb_generated.dart';

Future<void> main() async {
  await RustLib.init();
  runApp(const MyApp());
}

class MyApp extends StatelessWidget {
  const MyApp({super.key});

  @override
  Widget build(BuildContext context) {
    final someStruct = SomeNonOpaqueStruct(value: "foo");

    return MaterialApp(
      home: Scaffold(
        appBar: AppBar(title: const Text('flutter_rust_bridge quickstart')),
        body: Center(child: Text('Result: `${someStruct.doSomething()}`')),
      ),
    );
  }
}
