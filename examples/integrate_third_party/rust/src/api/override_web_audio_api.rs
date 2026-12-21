use crate::api::media_element::MyMediaElement;
use crate::calivene_generated::CALIVENE_HANDLER;
use calivene::for_generated::anyhow;
use calivene::{BaseAsyncRuntime, DartFnFuture};
use extend::ext;
use std::sync::Arc;
use web_audio_api::context::{
    AudioContext, AudioContextOptions, BaseAudioContext, OfflineAudioContext,
};
use web_audio_api::media_recorder::{Blob, BlobEvent, MediaRecorder, MediaRecorderOptions};
use web_audio_api::media_streams::{MediaStream, MediaStreamTrack};
use web_audio_api::node::*;
use web_audio_api::{
    AudioBuffer, AudioParam, AudioProcessingEvent, Event, OfflineAudioCompletionEvent,
};

#[ext]
pub impl AudioContext {
    fn calivene_override_try_new(options: AudioContextOptions) -> anyhow::Result<AudioContext> {
        AudioContext::try_new(options).map_err(|error| anyhow::anyhow!("{error}"))
    }

    fn calivene_override_decode_audio_data_sync(
        &self,
        input_path: String,
    ) -> anyhow::Result<AudioBuffer> {
        let input = std::fs::File::open(input_path)?;
        self.decode_audio_data_sync(input)
            .map_err(|e| anyhow::anyhow!("{:?}", e))
    }

    fn calivene_override_create_media_element_source(
        &self,
        media_element: &mut MyMediaElement,
    ) -> MediaElementAudioSourceNode {
        self.create_media_element_source(&mut media_element.0.lock().unwrap())
    }

    fn set_sink_id(&self, sink_id: String) -> anyhow::Result<()> {
        self.set_sink_id_sync(sink_id)
            .map_err(|e| anyhow::anyhow!("{:?}", e))
    }

    fn set_on_state_change(
        &self,
        callback: impl Fn(Event) -> DartFnFuture<()> + Send + Sync + 'static,
    ) {
        let callback = Arc::new(callback);
        self.set_onstatechange(move |event| {
            let callback_cloned = callback.clone();
            CALIVENE_HANDLER
                .async_runtime()
                .spawn(async move { callback_cloned(event).await });
        })
    }
}

#[ext(name = AnalyserNodeMiscExt)]
pub impl AnalyserNode {
    fn calivene_override_get_byte_time_domain_data(&mut self, len: usize) -> Vec<u8> {
        let mut bins = vec![0; len];
        self.get_byte_time_domain_data(&mut bins);
        bins
    }

    fn calivene_override_get_float_time_domain_data(&mut self, len: usize) -> Vec<f32> {
        let mut bins = vec![0.0; len];
        self.get_float_time_domain_data(&mut bins);
        bins
    }
}

#[ext]
pub impl OfflineAudioContext {
    fn set_on_complete(
        &self,
        callback: impl Fn(OfflineAudioCompletionEvent) -> DartFnFuture<()> + Send + Sync + 'static,
    ) {
        self.set_oncomplete(move |event| {
            CALIVENE_HANDLER
                .async_runtime()
                .spawn(async move { callback(event).await });
        })
    }
}

macro_rules! handle_audio_node_trait_impls_override {
    ($name:ident) => {
        #[ext]
        pub impl $name {
            fn calivene_override_connect(&self, dest: &dyn AudioNode) {
                self.connect(dest);
            }

            // NOTE: The `set_onprocessorerror` by web-audio-api is ignored,
            // while this one has a different name (note the "_")
            fn set_on_processor_error(
                &self,
                callback: impl Fn(String) -> DartFnFuture<()> + Send + 'static,
            ) {
                self.set_onprocessorerror(Box::new(|event| {
                    CALIVENE_HANDLER
                        .async_runtime()
                        .spawn(async move { callback(event.message).await });
                }))
            }
        }
    };
}

handle_audio_node_trait_impls_override!(AudioParam);
handle_audio_node_trait_impls_override!(AnalyserNode);
handle_audio_node_trait_impls_override!(AudioBufferSourceNode);
handle_audio_node_trait_impls_override!(AudioDestinationNode);
handle_audio_node_trait_impls_override!(BiquadFilterNode);
handle_audio_node_trait_impls_override!(ChannelMergerNode);
handle_audio_node_trait_impls_override!(ChannelSplitterNode);
handle_audio_node_trait_impls_override!(ConstantSourceNode);
handle_audio_node_trait_impls_override!(ConvolverNode);
handle_audio_node_trait_impls_override!(DelayNode);
handle_audio_node_trait_impls_override!(DynamicsCompressorNode);
handle_audio_node_trait_impls_override!(GainNode);
handle_audio_node_trait_impls_override!(IIRFilterNode);
handle_audio_node_trait_impls_override!(MediaElementAudioSourceNode);
handle_audio_node_trait_impls_override!(MediaStreamAudioDestinationNode);
handle_audio_node_trait_impls_override!(MediaStreamAudioSourceNode);
handle_audio_node_trait_impls_override!(MediaStreamTrackAudioSourceNode);
handle_audio_node_trait_impls_override!(OscillatorNode);
handle_audio_node_trait_impls_override!(PannerNode);
handle_audio_node_trait_impls_override!(ScriptProcessorNode);
handle_audio_node_trait_impls_override!(StereoPannerNode);
handle_audio_node_trait_impls_override!(WaveShaperNode);

macro_rules! handle_audio_scheduled_source_node_trait_impls_override {
    ($name:ident) => {
        pastey::paste! {
            #[ext(name=[<$name ScheduledSourceNodeMiscExt>])]
            pub impl $name {
                // NOTE: The original name was `set_onended` and here the new name has `_`
                fn set_on_ended(
                    &self,
                    callback: impl Fn(Event) -> DartFnFuture<()> + Send + 'static,
                ) {
                    self.set_onended(Box::new(|event| {
                        CALIVENE_HANDLER.async_runtime().spawn(async move { callback(event).await });
                    }))
                }
            }
        }
    };
}

handle_audio_scheduled_source_node_trait_impls_override!(ConstantSourceNode);
handle_audio_scheduled_source_node_trait_impls_override!(OscillatorNode);
handle_audio_scheduled_source_node_trait_impls_override!(AudioBufferSourceNode);

#[ext]
pub impl Event {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync, getter"))]
    fn type_(&self) -> String {
        self.type_.to_owned()
    }
}

#[ext(name = ScriptProcessorNodeMiscExt)]
pub impl ScriptProcessorNode {
    // NOTE: The original name was `set_onaudioprocess` and here the new name has `_`
    fn calivene_override_set_onaudioprocess(
        &self,
        callback: impl Fn(AudioProcessingEvent) -> DartFnFuture<()> + Send + 'static + std::marker::Sync,
    ) {
        let callback = Arc::new(callback);
        self.set_onaudioprocess(move |event| {
            let callback_cloned = callback.clone();
            CALIVENE_HANDLER
                .async_runtime()
                .spawn(async move { callback_cloned(event).await });
        })
    }
}

#[ext(name = AudioBufferSourceNodeMiscExt)]
pub impl AudioBufferSourceNode {
    // calls the regular fn `setBuffer()` after cloning the argument.
    fn calivene_override_set_buffer(&mut self, audio_buffer: &AudioBuffer) {
        let clone = audio_buffer.clone();
        self.set_buffer(clone)
    }
}

#[ext]
pub impl MediaRecorder {
    fn calivene_override_new(stream: &MediaStream) -> MediaRecorder {
        MediaRecorder::new(stream, MediaRecorderOptions::default())
    }

    fn new_with_options(
        stream: &MediaStream,
        options: MediaRecorderOptions,
    ) -> anyhow::Result<MediaRecorder> {
        anyhow::ensure!(
            MediaRecorder::is_type_supported(&options.mime_type),
            "Unsupported recording MIME type: {}",
            options.mime_type
        );
        Ok(MediaRecorder::new(stream, options))
    }

    fn set_on_data_available(
        &self,
        callback: impl Fn(BlobEvent) -> DartFnFuture<()> + Send + Sync + 'static,
    ) {
        let callback = Arc::new(callback);
        self.set_ondataavailable(move |event| {
            let callback = Arc::clone(&callback);
            CALIVENE_HANDLER
                .async_runtime()
                .spawn(async move { callback(event).await });
        });
    }
}

#[ext]
pub impl Blob {
    fn calivene_override_type_(&self) -> String {
        self.type_().to_owned()
    }
}

#[ext]
pub impl BlobEvent {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync, getter"))]
    fn blob(&self) -> Vec<u8> {
        self.blob.data.clone()
    }

    /// Move the recording bytes out of this event without cloning the payload.
    fn take_blob(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.blob.data)
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync, setter"))]
    fn set_blob(&mut self, blob: Vec<u8>) {
        self.blob.data = blob;
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync, getter"))]
    fn mime_type(&self) -> String {
        self.blob.type_().to_owned()
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync, getter"))]
    fn timecode(&self) -> f64 {
        self.timecode
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync, setter"))]
    fn set_timecode(&mut self, timecode: f64) {
        self.timecode = timecode;
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync, getter"))]
    fn event(&self) -> Event {
        self.event.clone()
    }

    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync, setter"))]
    fn set_event(&mut self, event: Event) {
        self.event = event;
    }
}

#[ext(name = MediaStreamAudioDestinationNodeMiscExt)]
pub impl MediaStreamAudioDestinationNode {
    // Match the owned stream returned by MediaStream::from_tracks. Tracks share their audio state.
    fn calivene_override_stream(&self) -> MediaStream {
        self.stream().clone()
    }
}

#[ext]
pub impl MediaStream {
    fn calivene_override_get_tracks(&self) -> Vec<MediaStreamTrack> {
        self.get_tracks().to_owned()
    }
}

#[ext(name = WaveShaperNodeMiscExt)]
pub impl WaveShaperNode {
    fn calivene_override_curve(&self) -> Option<Vec<f32>> {
        self.curve().map(|x| x.to_owned())
    }
}
