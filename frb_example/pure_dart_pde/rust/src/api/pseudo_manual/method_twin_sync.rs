// NOTE: This file is mimicking how a human developer writes tests,
// and is auto-generated from `method.rs` by frb_internal
// Please do not modify manually, but modify the origin and re-run frb_internal generator

// AUTO-GENERATED FROM frb_example/pure_dart, DO NOT EDIT

use crate::frb_generated::StreamSink;
use crate::frb_generated::CALIVENE_HANDLER;
use calivene::for_generated::BaseThreadPool;
use calivene::{frb, transfer};

#[derive(Debug, Clone)]
pub struct Log2TwinSync {
    pub key: u32,
    pub value: String,
}

pub struct ConcatenateWithTwinSync {
    pub a: String,
}

impl ConcatenateWithTwinSync {
    #[calivene::frb(sync)]
    pub fn new_twin_sync(a: String) -> ConcatenateWithTwinSync {
        ConcatenateWithTwinSync { a }
    }

    #[calivene::frb(sync)]
    pub fn concatenate_twin_sync(&self, b: String) -> String {
        format!("{}{b}", self.a)
    }

    #[calivene::frb(sync)]
    pub fn concatenate_static_twin_sync(a: String, b: String) -> String {
        format!("{a}{b}")
    }

    #[frb(getter)]
    #[calivene::frb(sync)]
    pub fn simple_getter_twin_sync(&self) -> String {
        self.a.clone()
    }

    #[calivene::frb(sync)]
    pub fn handle_some_stream_sink_twin_sync(
        &self,
        key: u32,
        max: u32,
        sink: StreamSink<Log2TwinSync>,
    ) {
        let a = self.a.clone();
        (CALIVENE_HANDLER.thread_pool()).execute(transfer!(|| {
            for i in 0..max {
                sink.add(Log2TwinSync {
                    key,
                    value: format!("{a}{i}"),
                })
                .unwrap();
            }
        }));
    }

    #[calivene::frb(sync)]
    pub fn handle_some_stream_sink_at_1_twin_sync(&self, sink: StreamSink<u32>) {
        (CALIVENE_HANDLER.thread_pool()).execute(transfer!(|| {
            for i in 0..5 {
                sink.add(i).unwrap();
            }
        }));
    }

    #[calivene::frb(sync)]
    pub fn handle_some_static_stream_sink_twin_sync(
        key: u32,
        max: u32,
        sink: StreamSink<Log2TwinSync>,
    ) {
        (CALIVENE_HANDLER.thread_pool()).execute(transfer!(|| {
            for i in 0..max {
                sink.add(Log2TwinSync {
                    key,
                    value: i.to_string(),
                })
                .unwrap();
            }
        }));
    }

    #[calivene::frb(sync)]
    pub fn handle_some_static_stream_sink_single_arg_twin_sync(sink: StreamSink<u32>) {
        (CALIVENE_HANDLER.thread_pool()).execute(transfer!(|| {
            for i in 0..5 {
                sink.add(i).unwrap();
            }
        }));
    }
}

pub struct SumWithTwinSync {
    pub x: u32,
}

impl SumWithTwinSync {
    #[calivene::frb(sync)]
    pub fn sum_twin_sync(&self, y: u32, z: u32) -> u32 {
        self.x + y + z
    }
}

#[calivene::frb(sync)]
pub fn get_sum_struct_twin_sync() -> SumWithTwinSync {
    SumWithTwinSync { x: 21 }
}

#[calivene::frb(sync)]
pub fn get_sum_array_twin_sync(a: u32, b: u32, c: u32) -> [SumWithTwinSync; 3] {
    [
        SumWithTwinSync { x: a },
        SumWithTwinSync { x: b },
        SumWithTwinSync { x: c },
    ]
}

pub struct MyCallableTwinSync {
    pub one: String,
}

impl MyCallableTwinSync {
    #[calivene::frb(sync)]
    pub fn call(&self, two: String) -> String {
        self.one.clone() + &two
    }
}

pub struct SimpleStructTwinSync {
    pub one: String,
}

impl SimpleStructTwinSync {
    #[calivene::frb(sync)]
    pub fn return_self_twin_sync(one: String) -> Self {
        Self { one }
    }

    #[calivene::frb(sync)]
    pub fn receiver_borrow_twin_sync(&self) -> String {
        self.one.to_owned()
    }

    #[calivene::frb(sync)]
    pub fn receiver_own_twin_sync(self) -> String {
        self.one.to_owned()
    }

    #[calivene::frb(sync)]
    pub fn arg_self_twin_sync(a: Self, b: Self) -> String {
        a.one + &b.one
    }

    #[calivene::frb(sync)]
    pub fn vec_self_twin_sync(arg: Vec<Self>) -> Vec<String> {
        arg.into_iter().map(|x| x.one).collect()
    }
}

// #1818
pub enum SimpleEnumTwinSync {
    First,
    Second(String),
}

impl SimpleEnumTwinSync {
    #[calivene::frb(sync)]
    pub fn return_self_twin_sync(one: String) -> Self {
        Self::Second(one)
    }

    #[calivene::frb(sync)]
    pub fn simple_method_twin_sync(&self) -> String {
        match self {
            SimpleEnumTwinSync::First => "".to_owned(),
            SimpleEnumTwinSync::Second(inner) => inner.to_owned(),
        }
    }
}

// #1870
pub enum SimplePrimitiveEnumTwinSync {
    First,
    Second,
}

impl SimplePrimitiveEnumTwinSync {
    #[calivene::frb(sync)]
    pub fn simple_method_twin_sync(&self) -> i32 {
        match self {
            SimplePrimitiveEnumTwinSync::First => 100,
            SimplePrimitiveEnumTwinSync::Second => 200,
        }
    }
}

// #1838
pub struct StaticOnlyTwinSync {
    pub one: String,
}

impl StaticOnlyTwinSync {
    #[calivene::frb(sync)]
    pub fn static_method_twin_sync(a: i32) -> i32 {
        a
    }
}

// #1838
#[frb(opaque)]
pub struct StaticGetterOnlyTwinSync {}

impl StaticGetterOnlyTwinSync {
    #[frb(getter)]
    #[calivene::frb(sync)]
    pub fn static_getter_twin_sync() -> i32 {
        42
    }
}
