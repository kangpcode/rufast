import 'dart:convert';
import 'package:http/http.dart' as http;

class RufastApiClient {
  RufastApiClient({this.baseUrl = 'http://127.0.0.1:3000'});

  final String baseUrl;

  Future<Map<String, dynamic>> invoke(String action, Map<String, dynamic> input) async {
    final uri = Uri.parse('$baseUrl/api/$action');
    final resp = await http.post(
      uri,
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode(input),
    );
    if (resp.statusCode >= 400) {
      throw Exception('Rufast error ${resp.statusCode}: ${resp.body}');
    }
    return jsonDecode(resp.body) as Map<String, dynamic>;
  }
}
EOF