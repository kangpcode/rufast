import 'package:flutter/material.dart';
import 'api_client.dart';

void main() {
  runApp(const RufastApp());
}

class RufastApp extends StatelessWidget {
  const RufastApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'Rufast',
      home: const HomePage(),
    );
  }
}

class HomePage extends StatefulWidget {
  const HomePage({super.key});

  @override
  State<HomePage> createState() => _HomePageState();
}

class _HomePageState extends State<HomePage> {
  final _client = RufastApiClient();
  String _result = 'Tap to ping';

  Future<void> _ping() async {
    try {
      final res = await _client.invoke('health.ping', {'message': 'hi'});
      setState(() => _result = res.toString());
    } catch (e) {
      setState(() => _result = e.toString());
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Rufast')),
      body: Center(
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Text(_result),
            const SizedBox(height: 16),
            ElevatedButton(onPressed: _ping, child: const Text('Ping')),
          ],
        ),
      ),
    );
  }
}
EOF