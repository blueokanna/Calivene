use delegate_attr::delegate;
use std::sync::Mutex;

// TODO: Dart rename `MyMediaElement` -> `MediaElement`
#[cfg_attr(calivene_expand, allow(reason = "calivene: opaque"))]
pub struct MyMediaElement(pub(crate) Mutex<web_audio_api::MediaElement>);

#[delegate(self.0.lock().unwrap())]
impl MyMediaElement {
    pub fn current_time(&self) -> f64 {}

    pub fn set_current_time(&self, value: f64) {}

    pub fn loop_(&self) -> bool {}

    pub fn set_loop(&self, value: bool) {}

    pub fn play(&self) {}

    pub fn pause(&self) {}

    pub fn paused(&self) -> bool {}

    pub fn playback_rate(&self) -> f64 {}

    pub fn set_playback_rate(&self, value: f64) {}
}

impl MyMediaElement {
    #[cfg_attr(calivene_expand, allow(reason = "calivene: sync"))]
    pub fn new(file: String) -> anyhow::Result<MyMediaElement> {
        Ok(MyMediaElement(Mutex::new(
            web_audio_api::MediaElement::new(file).map_err(|err| anyhow::anyhow!("{:?}", err))?,
        )))
    }
}
