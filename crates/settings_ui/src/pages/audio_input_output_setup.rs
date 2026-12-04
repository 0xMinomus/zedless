use gpui::{AnyElement, App, Empty, IntoElement as _, Window};
use settings::{AudioInputDeviceName, AudioOutputDeviceName};

use crate::{SettingField, SettingsFieldMetadata, SettingsUiFile};

pub fn render_input_audio_device_dropdown(
    _field: SettingField<AudioInputDeviceName>,
    _file: SettingsUiFile,
    _metadata: Option<&SettingsFieldMetadata>,
    _title: &'static str,
    _description: &'static str,
    _window: &mut Window,
    _cx: &mut App,
) -> AnyElement {
    Empty.into_any_element()
}

pub fn render_output_audio_device_dropdown(
    _field: SettingField<AudioOutputDeviceName>,
    _file: SettingsUiFile,
    _metadata: Option<&SettingsFieldMetadata>,
    _title: &'static str,
    _description: &'static str,
    _window: &mut Window,
    _cx: &mut App,
) -> AnyElement {
    Empty.into_any_element()
}
