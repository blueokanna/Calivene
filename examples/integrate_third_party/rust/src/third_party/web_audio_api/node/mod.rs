#[cfg(calivene_expand)]
use web_audio_api::node::*;

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl AnalyserNode {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn get_float_frequency_data() {}

    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn get_byte_frequency_data() {}
}

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl AudioBufferSourceNode {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn buffer() {}
}

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl BiquadFilterNode {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn get_frequency_response() {}
}

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl ConvolverNode {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn buffer() {}
}

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl IIRFilterNode {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn get_frequency_response() {}
}

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
impl WaveShaperNode {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    pub fn curve() {}
}

#[cfg(calivene_expand)]
#[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
#[cfg_attr(calivene_expand, allow(reason = "calivene: generate_implementor_enum"))]
pub trait AudioNode {
    // This returns borrowed type, but users usually already has the context (otherwise they seem
    // cannot create this node). Thus, we ignore this function currently.
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn context();
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn set_onprocessorerror();
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn connect_from_output_to_input();
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn disconnect_dest();
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn disconnect_dest_from_output();
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn disconnect_dest_from_output_to_input();

    // The trait definition and implementation has conflicting parameter names ("v" vs "value"),
    // thus we ignore it temporarily. To fix it, maybe we should PR the web-audio-api
    // library to ensure parameter names agree.
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn set_channel_count();
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn set_channel_count_mode();
    #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
    fn set_channel_interpretation();
}

#[macro_export]
macro_rules! handle_audio_node_trait_impls_marker {
    ($name:ident) => {
        #[cfg(calivene_expand)]
        #[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
        impl $name {
            // Please refer to comments in `AudioNode`
            #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
            pub fn context() {}
            #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
            pub fn set_onprocessorerror() {}
            #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
            pub fn connect_from_output_to_input() {}
            #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
            pub fn disconnect_dest() {}
            #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
            pub fn disconnect_dest_from_output() {}
            #[cfg_attr(calivene_expand, allow(reason = "calivene: ignore"))]
            pub fn disconnect_dest_from_output_to_input() {}
        }
    };
}

handle_audio_node_trait_impls_marker!(AnalyserNode);
handle_audio_node_trait_impls_marker!(AudioBufferSourceNode);
handle_audio_node_trait_impls_marker!(AudioDestinationNode);
handle_audio_node_trait_impls_marker!(BiquadFilterNode);
handle_audio_node_trait_impls_marker!(ChannelMergerNode);
handle_audio_node_trait_impls_marker!(ChannelSplitterNode);
handle_audio_node_trait_impls_marker!(ConstantSourceNode);
handle_audio_node_trait_impls_marker!(ConvolverNode);
handle_audio_node_trait_impls_marker!(DelayNode);
handle_audio_node_trait_impls_marker!(DynamicsCompressorNode);
handle_audio_node_trait_impls_marker!(GainNode);
handle_audio_node_trait_impls_marker!(IIRFilterNode);
handle_audio_node_trait_impls_marker!(MediaElementAudioSourceNode);
handle_audio_node_trait_impls_marker!(MediaStreamAudioDestinationNode);
handle_audio_node_trait_impls_marker!(MediaStreamAudioSourceNode);
handle_audio_node_trait_impls_marker!(MediaStreamTrackAudioSourceNode);
handle_audio_node_trait_impls_marker!(OscillatorNode);
handle_audio_node_trait_impls_marker!(PannerNode);
handle_audio_node_trait_impls_marker!(ScriptProcessorNode);
handle_audio_node_trait_impls_marker!(StereoPannerNode);
handle_audio_node_trait_impls_marker!(WaveShaperNode);

#[macro_export]
macro_rules! handle_getter_audio_param {
    ($struct_name:ident ; $($func_name:ident),+) => {
        #[cfg(calivene_expand)]
        #[cfg_attr(calivene_expand, allow(reason = "calivene: external"))]
        impl $struct_name {
            $(
                #[cfg_attr(calivene_expand, allow(reason = "calivene: proxy, sync, getter"))]
                pub fn $func_name() {}
            )+
        }
    };
}

handle_getter_audio_param!(AudioBufferSourceNode; playback_rate, detune);
handle_getter_audio_param!(BiquadFilterNode; gain, frequency, detune, q);
handle_getter_audio_param!(ConstantSourceNode; offset);
handle_getter_audio_param!(DelayNode; delay_time);
handle_getter_audio_param!(DynamicsCompressorNode; attack, knee, ratio, release, threshold);
handle_getter_audio_param!(GainNode; gain);
handle_getter_audio_param!(OscillatorNode; frequency, detune);
handle_getter_audio_param!(PannerNode; position_x, position_y, position_z, orientation_x, orientation_y, orientation_z);
handle_getter_audio_param!(StereoPannerNode; pan);
