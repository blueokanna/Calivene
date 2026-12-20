// This is a generated file - do not edit.
//
// Generated from protobuf_for_benchmark.proto.

// @dart = 3.3

// ignore_for_file: annotate_overrides, camel_case_types, comment_references
// ignore_for_file: constant_identifier_names
// ignore_for_file: curly_braces_in_flow_control_structures
// ignore_for_file: deprecated_member_use_from_same_package, library_prefixes
// ignore_for_file: non_constant_identifier_names, prefer_relative_imports

import 'dart:core' as $core;

import 'package:protobuf/protobuf.dart' as $pb;

export 'package:protobuf/protobuf.dart' show GeneratedMessageGenericExtensions;

class BinaryTreeProtobuf extends $pb.GeneratedMessage {
  factory BinaryTreeProtobuf({
    $core.String? name,
    BinaryTreeProtobuf? left,
    BinaryTreeProtobuf? right,
  }) {
    final result = BinaryTreeProtobuf._();
    if (name != null) result.name = name;
    if (left != null) result.left = left;
    if (right != null) result.right = right;
    return result;
  }

  BinaryTreeProtobuf._();

  factory BinaryTreeProtobuf.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      BinaryTreeProtobuf()..mergeFromBuffer(data, registry);
  factory BinaryTreeProtobuf.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      BinaryTreeProtobuf()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'BinaryTreeProtobuf',
      createEmptyInstance: BinaryTreeProtobuf.$_createMessage)
    ..aOS(1, _omitFieldNames ? '' : 'name')
    ..aOM<BinaryTreeProtobuf>(2, _omitFieldNames ? '' : 'left',
        subBuilder: BinaryTreeProtobuf.$_createMessage)
    ..aOM<BinaryTreeProtobuf>(3, _omitFieldNames ? '' : 'right',
        subBuilder: BinaryTreeProtobuf.$_createMessage)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  BinaryTreeProtobuf clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  BinaryTreeProtobuf copyWith(void Function(BinaryTreeProtobuf) updates) =>
      super.copyWith((message) => updates(message as BinaryTreeProtobuf))
          as BinaryTreeProtobuf;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use BinaryTreeProtobuf() / BinaryTreeProtobuf.new instead')
  static BinaryTreeProtobuf create() => BinaryTreeProtobuf._();
  static $pb.GeneratedMessage $_createMessage() => BinaryTreeProtobuf._();
  @$core.override
  BinaryTreeProtobuf createEmptyInstance() => BinaryTreeProtobuf._();
  @$core.pragma('dart2js:noInline')
  static BinaryTreeProtobuf getDefault() => _defaultInstance ??=
      $pb.GeneratedMessage.$_defaultFor<BinaryTreeProtobuf>(
          BinaryTreeProtobuf.$_createMessage);
  static BinaryTreeProtobuf? _defaultInstance;

  @$pb.TagNumber(1)
  $core.String get name => $_getSZ(0);
  @$pb.TagNumber(1)
  set name($core.String value) => $_setString(0, value);
  @$pb.TagNumber(1)
  $core.bool hasName() => $_has(0);
  @$pb.TagNumber(1)
  void clearName() => $_clearField(1);

  @$pb.TagNumber(2)
  BinaryTreeProtobuf get left => $_getN(1);
  @$pb.TagNumber(2)
  set left(BinaryTreeProtobuf value) => $_setField(2, value);
  @$pb.TagNumber(2)
  $core.bool hasLeft() => $_has(1);
  @$pb.TagNumber(2)
  void clearLeft() => $_clearField(2);
  @$pb.TagNumber(2)
  BinaryTreeProtobuf ensureLeft() => $_ensure(1);

  @$pb.TagNumber(3)
  BinaryTreeProtobuf get right => $_getN(2);
  @$pb.TagNumber(3)
  set right(BinaryTreeProtobuf value) => $_setField(3, value);
  @$pb.TagNumber(3)
  $core.bool hasRight() => $_has(2);
  @$pb.TagNumber(3)
  void clearRight() => $_clearField(3);
  @$pb.TagNumber(3)
  BinaryTreeProtobuf ensureRight() => $_ensure(2);
}

class BlobProtobuf extends $pb.GeneratedMessage {
  factory BlobProtobuf({
    $core.List<$core.int>? first,
    $core.List<$core.int>? second,
    $core.List<$core.int>? third,
  }) {
    final result = BlobProtobuf._();
    if (first != null) result.first = first;
    if (second != null) result.second = second;
    if (third != null) result.third = third;
    return result;
  }

  BlobProtobuf._();

  factory BlobProtobuf.fromBuffer($core.List<$core.int> data,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      BlobProtobuf()..mergeFromBuffer(data, registry);
  factory BlobProtobuf.fromJson($core.String json,
          [$pb.ExtensionRegistry registry = $pb.ExtensionRegistry.EMPTY]) =>
      BlobProtobuf()..mergeFromJson(json, registry);

  static final $pb.BuilderInfo _i = $pb.BuilderInfo(
      _omitMessageNames ? '' : 'BlobProtobuf',
      createEmptyInstance: BlobProtobuf.$_createMessage)
    ..a<$core.List<$core.int>>(
        1, _omitFieldNames ? '' : 'first', $pb.PbFieldType.OY)
    ..a<$core.List<$core.int>>(
        2, _omitFieldNames ? '' : 'second', $pb.PbFieldType.OY)
    ..a<$core.List<$core.int>>(
        3, _omitFieldNames ? '' : 'third', $pb.PbFieldType.OY)
    ..hasRequiredFields = false;

  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  BlobProtobuf clone() => deepCopy();
  @$core.Deprecated('See https://github.com/google/protobuf.dart/issues/998.')
  BlobProtobuf copyWith(void Function(BlobProtobuf) updates) =>
      super.copyWith((message) => updates(message as BlobProtobuf))
          as BlobProtobuf;

  @$core.override
  $pb.BuilderInfo get info_ => _i;

  @$core.pragma('dart2js:noInline')
  @$core.Deprecated('Use BlobProtobuf() / BlobProtobuf.new instead')
  static BlobProtobuf create() => BlobProtobuf._();
  static $pb.GeneratedMessage $_createMessage() => BlobProtobuf._();
  @$core.override
  BlobProtobuf createEmptyInstance() => BlobProtobuf._();
  @$core.pragma('dart2js:noInline')
  static BlobProtobuf getDefault() =>
      _defaultInstance ??= $pb.GeneratedMessage.$_defaultFor<BlobProtobuf>(
          BlobProtobuf.$_createMessage);
  static BlobProtobuf? _defaultInstance;

  @$pb.TagNumber(1)
  $core.List<$core.int> get first => $_getN(0);
  @$pb.TagNumber(1)
  set first($core.List<$core.int> value) => $_setBytes(0, value);
  @$pb.TagNumber(1)
  $core.bool hasFirst() => $_has(0);
  @$pb.TagNumber(1)
  void clearFirst() => $_clearField(1);

  @$pb.TagNumber(2)
  $core.List<$core.int> get second => $_getN(1);
  @$pb.TagNumber(2)
  set second($core.List<$core.int> value) => $_setBytes(1, value);
  @$pb.TagNumber(2)
  $core.bool hasSecond() => $_has(1);
  @$pb.TagNumber(2)
  void clearSecond() => $_clearField(2);

  @$pb.TagNumber(3)
  $core.List<$core.int> get third => $_getN(2);
  @$pb.TagNumber(3)
  set third($core.List<$core.int> value) => $_setBytes(2, value);
  @$pb.TagNumber(3)
  $core.bool hasThird() => $_has(2);
  @$pb.TagNumber(3)
  void clearThird() => $_clearField(3);
}

const $core.bool _omitFieldNames =
    $core.bool.fromEnvironment('protobuf.omit_field_names');
const $core.bool _omitMessageNames =
    $core.bool.fromEnvironment('protobuf.omit_message_names');
