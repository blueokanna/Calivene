// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `tzcraft_type_test.dart` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

// AUTO-GENERATED FROM examples/pure_dart, DO NOT EDIT

import 'package:calivene_example_pure_dart_pde/src/rust/api/pseudo_manual/tzcraft_type_twin_rust_async.dart';
import 'package:calivene_example_pure_dart_pde/src/rust/calivene_generated.dart';
import 'package:test/test.dart';

import '../../test_utils.dart';

Future<void> main({bool skipRustLibInit = false}) async {
  if (!skipRustLibInit) await RustLib.init();

  test('DateTime<Utc>', () async {
    final date = DateTime.utc(2022, 09, 10, 20, 48, 53, 123, 0);
    final resp = await datetimeUtcTwinRustAsync(d: date);
    expect(resp.year, date.year);
    expect(resp.month, date.month);
    expect(resp.day, date.day);
    expect(resp.hour, date.hour);
    expect(resp.minute, date.minute);
    expect(resp.second, date.second);
    expect(resp.millisecondsSinceEpoch, date.millisecondsSinceEpoch);
    expect(resp.microsecondsSinceEpoch, date.microsecondsSinceEpoch);
  });

  test('Local DateTime maps to a UTC instant', () async {
    final date = DateTime(2022, 09, 10, 20, 48, 53, 123, 0);
    final utc = await datetimeLocalTwinRustAsync(d: date);
    expect(utc.isUtc, isTrue);
    final resp = utc.toLocal();
    expect(resp.year, date.year);
    expect(resp.month, date.month);
    expect(resp.day, date.day);
    expect(resp.hour, date.hour);
    expect(resp.minute, date.minute);
    expect(resp.second, date.second);
    expect(resp.millisecondsSinceEpoch, date.millisecondsSinceEpoch);
    expect(resp.microsecondsSinceEpoch, date.microsecondsSinceEpoch);
  });

  test('NaiveDateTime', () async {
    final date = DateTime.utc(2022, 09, 10, 20, 48, 53, 123, 0);
    final resp = await naivedatetimeTwinRustAsync(d: date);
    expect(resp.year, date.year);
    expect(resp.month, date.month);
    expect(resp.day, date.day);
    expect(resp.hour, date.hour);
    expect(resp.minute, date.minute);
    expect(resp.second, date.second);
    expect(resp.millisecondsSinceEpoch, date.millisecondsSinceEpoch);
    expect(resp.microsecondsSinceEpoch, date.microsecondsSinceEpoch);
  });

  test('NaiveDate', () async {
    final date = DateTime.utc(2022, 09, 10, 20, 48, 53, 123, 0);
    final resp = await naivedateTwinRustAsync(d: date);
    expect(resp.isUtc, true);
    expect(resp.year, date.year);
    expect(resp.month, date.month);
    expect(resp.day, date.day);
    expect(resp.hour, 0);
    expect(resp.minute, 0);
    expect(resp.second, 0);
    expect(resp.millisecond, 0);
    expect(resp.microsecond, 0);
  });

  test('Empty DateTime', () async {
    final resp = await optionalEmptyDatetimeUtcTwinRustAsync(d: null);
    expect(resp, null);
  });

  test('Duration', () async {
    final d = Duration(hours: 4);
    final resp = await durationTwinRustAsync(d: d);
    expect(resp.inHours, d.inHours);
  });

  test('List<Duration>', () async {
    final expected = [
      Duration(days: 1),
      Duration(days: 10),
      Duration(days: 100),
      Duration(milliseconds: 333),
      if (!kIsWeb) Duration(microseconds: 333),
    ];
    final now = DateTime.now();
    final durations = await handleTimestampsTwinRustAsync(
      timestamps: expected.map(now.subtract).toList(),
      epoch: now,
    );
    expect(durations, expected);
  });

  test('List<DateTime>', () async {
    final expected = [
      Duration(days: 3),
      Duration(hours: 2),
      Duration(seconds: 1),
      Duration(milliseconds: 500),
      if (!kIsWeb) Duration(microseconds: 400),
    ];
    final now = DateTime.now();
    final result = await handleDurationsTwinRustAsync(
      durations: expected,
      since: now,
    );
    expect(result, expected.map((duration) => now.subtract(duration).toUtc()));
  });

  test('Combined Tzcraft types', () async {
    final test = await testTzcraftTwinRustAsync();
    expect(test.dt!.millisecondsSinceEpoch, 1631297333000);
    expect(test.dt2!.millisecondsSinceEpoch, 1631297333000);
    expect(test.da!.millisecondsSinceEpoch, 1631232000000);
    expect(test.du, Duration(hours: 4));
  });

  test('combined tzcraft types precise', () async {
    final datetime_1 = DateTime.utc(2002, 02, 23, 12, 13, 55);
    final datetime_2 = DateTime.utc(1800, 01, 23, 12, 56, 25);
    final date_2 = DateTime.utc(1800, 01, 23);
    final duration = Duration(hours: 4);

    final result = await testPreciseTzcraftTwinRustAsync();

    expect(
      result.dt!.millisecondsSinceEpoch,
      datetime_1.millisecondsSinceEpoch,
    );
    expect(
      result.dt2!.millisecondsSinceEpoch,
      datetime_2.millisecondsSinceEpoch,
    );
    expect(result.da!.millisecondsSinceEpoch, date_2.millisecondsSinceEpoch);
    expect(result.du!.inHours, duration.inHours);
  });

  test('nested tzcraft types', () async {
    const duration = Duration(hours: 4);
    final naive_date_time = DateTime.utc(2022, 09, 10, 20, 48, 53, 123, 0);
    final local = DateTime.now();
    final utc = DateTime.now().toUtc();
    final difference = await howLongDoesItTakeTwinRustAsync(
      mine: FeatureTzcraftTwinRustAsync(
        utc: utc,
        local: local,
        duration: duration,
        naiveDate: naive_date_time,
        naiveDateTime: naive_date_time,
      ),
    );
    debugPrint('$difference');
  });
}
