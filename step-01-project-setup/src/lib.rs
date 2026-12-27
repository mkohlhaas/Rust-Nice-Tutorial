use nice_plug::prelude::*;
use std::num::NonZeroU32;
use std::sync::Arc;

/// Parameter definitions — empty for now (Step 3 will add parameters).
#[derive(Default, Params)]
struct TutorialParams {}

/// The plugin struct.
#[derive(Default)]
struct TutorialPlugin {
    params: Arc<TutorialParams>,
}

impl Plugin for TutorialPlugin {
    const NAME: &'static str = "Tutorial Plugin";
    const VENDOR: &'static str = "Tutorial";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    type SysExMessage = ();
    type BackgroundTask = ();
    type Editor = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn activate(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        _buffer_config: &BufferConfig,
        _context: &mut impl ActivateContext<Self>,
    ) -> bool {
        true
    }

    fn reset(&mut self) {}

    fn process(
        &mut self,
        _buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        // Identity: pass audio straight through unchanged.
        ProcessStatus::Normal
    }

    fn deactivate(&mut self) {}
}

/// ClapPlugin metadata.
impl ClapPlugin for TutorialPlugin {
    const CLAP_ID: &'static str = "com.tutorial.plugin";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Step 1: Project setup");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::Utility];
}

nice_export_clap!(TutorialPlugin);
