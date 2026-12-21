// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `benchmark_api.rs` by calivene_internal
// Please do not modify manually, but modify the origin and re-run calivene_internal generator

#![allow(unused_variables)]

use crate::auxiliary::protobuf_for_benchmark::{BinaryTreeProtobuf, BlobProtobuf};
use lazy_static::lazy_static;
use protobuf::Message;
use std::collections::HashMap;
use std::hint::black_box;

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_void_twin_sync_sse() {}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_input_bytes_twin_sync_sse(bytes: Vec<u8>) -> i32 {
    bytes.into_iter().map(|x| x as i32).sum()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_output_bytes_twin_sync_sse(size: i32) -> Vec<u8> {
    vec![0; size as usize]
}

#[derive(Clone, Debug, nextjson::NsonSerialize, nextjson::NsonDeserialize)]
pub struct BenchmarkBinaryTreeTwinSyncSse {
    pub name: String,
    // Custom encoding marks the recursive fields as opaque to the schema derive.
    #[njson(serialize_with = "nextjson::NsonSerialize::nextencode")]
    pub left: Option<Box<BenchmarkBinaryTreeTwinSyncSse>>,
    #[njson(serialize_with = "nextjson::NsonSerialize::nextencode")]
    pub right: Option<Box<BenchmarkBinaryTreeTwinSyncSse>>,
}

fn create_binary_tree(depth: i32, name: &str) -> BenchmarkBinaryTreeTwinSyncSse {
    if depth == 0 {
        BenchmarkBinaryTreeTwinSyncSse {
            name: name.to_owned(),
            left: None,
            right: None,
        }
    } else {
        BenchmarkBinaryTreeTwinSyncSse {
            name: name.to_owned(),
            left: Some(Box::new(create_binary_tree(depth - 1, name))),
            right: Some(Box::new(create_binary_tree(depth - 1, name))),
        }
    }
}

fn create_binary_tree_protobuf(depth: i32, name: &str) -> BinaryTreeProtobuf {
    let mut node = BinaryTreeProtobuf {
        name: name.to_owned(),
        ..Default::default()
    };
    if depth > 0 {
        node.left = protobuf::MessageField::some(create_binary_tree_protobuf(depth - 1, name));
        node.right = protobuf::MessageField::some(create_binary_tree_protobuf(depth - 1, name));
    }
    node
}

fn create_binary_tree_map<T>(creator: impl Fn(i32, &str) -> T) -> HashMap<i32, T> {
    let mut m = HashMap::new();
    for depth in vec![0, 5, 10].into_iter() {
        m.insert(depth, creator(depth, "HelloWorld"));
    }
    m
}

lazy_static! {
    static ref BINARY_TREES: HashMap<i32, BenchmarkBinaryTreeTwinSyncSse> =
        create_binary_tree_map(create_binary_tree);
    static ref BINARY_TREES_PROTOBUF: HashMap<i32, BinaryTreeProtobuf> =
        create_binary_tree_map(create_binary_tree_protobuf);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_binary_tree_input_twin_sync_sse(tree: BenchmarkBinaryTreeTwinSyncSse) {
    black_box(tree);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_binary_tree_output_twin_sync_sse(depth: i32) -> BenchmarkBinaryTreeTwinSyncSse {
    BINARY_TREES.get(&depth).unwrap().to_owned()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_binary_tree_input_protobuf_twin_sync_sse(raw: Vec<u8>) {
    let data = BinaryTreeProtobuf::parse_from_bytes(&raw).unwrap();
    black_box(data);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_binary_tree_output_protobuf_twin_sync_sse(depth: i32) -> Vec<u8> {
    BINARY_TREES_PROTOBUF
        .get(&depth)
        .unwrap()
        .write_to_bytes()
        .unwrap()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_binary_tree_input_json_twin_sync_sse(raw: String) {
    let obj: BenchmarkBinaryTreeTwinSyncSse = nextjson::from_str(&raw).unwrap();
    black_box(obj);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_binary_tree_output_json_twin_sync_sse(depth: i32) -> String {
    nextjson::to_string(BINARY_TREES.get(&depth).unwrap()).unwrap()
}

#[derive(Clone, Debug, nextjson::NsonSerialize, nextjson::NsonDeserialize)]
pub struct BenchmarkBlobTwinSyncSse {
    pub first: Vec<u8>,
    pub second: Vec<u8>,
    pub third: Vec<u8>,
}

fn create_blob(size: i32) -> BenchmarkBlobTwinSyncSse {
    let data = vec![0; size as _];
    BenchmarkBlobTwinSyncSse {
        first: data.clone(),
        second: data.clone(),
        third: data,
    }
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_blob_input_twin_sync_sse(blob: BenchmarkBlobTwinSyncSse) {
    black_box(blob);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_blob_output_twin_sync_sse(size: i32) -> BenchmarkBlobTwinSyncSse {
    create_blob(size)
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_blob_input_protobuf_twin_sync_sse(raw: Vec<u8>) {
    let data = BlobProtobuf::parse_from_bytes(&raw).unwrap();
    black_box(data);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_blob_output_protobuf_twin_sync_sse(size: i32) -> Vec<u8> {
    let data = vec![0; size as _];
    let output = BlobProtobuf {
        first: data.clone(),
        second: data.clone(),
        third: data,
        ..Default::default()
    };
    output.write_to_bytes().unwrap()
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_blob_input_json_twin_sync_sse(raw: String) {
    let obj: BenchmarkBlobTwinSyncSse = nextjson::from_str(&raw).unwrap();
    black_box(obj);
}

#[cfg_attr(calivene_expand, allow(reason = "calivene: serialize"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
pub fn benchmark_blob_output_json_twin_sync_sse(size: i32) -> String {
    nextjson::to_string(&create_blob(size)).unwrap()
}
