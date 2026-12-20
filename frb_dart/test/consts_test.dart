@TestOn('vm')
library;

import 'package:calivene/src/consts.dart';
import 'package:test/test.dart';

void main() {
  test('kIsWeb is false on the VM', () {
    expect(kIsWeb, isFalse);
  });
}
