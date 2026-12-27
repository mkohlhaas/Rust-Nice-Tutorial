use nice_plug::prelude::*;
use nice_plug::wrapper::clap::features::ClapFeature;
use nice_plug::wrapper::clap::ClapPlugin;
use nice_plug::params::smoothing::SmoothingStyle;
use std::num::NonZeroU32;
use std::sync::Arc;

/// Plugin parameters with a gain control.
#[derive(Params)]
struct TutorialParams {
    /// Input gain: 0.0 = silence, 1.0 = unity, 2.0 = +6 dB.
    #[id = "gain"]
    gain: FloatParam,
}

impl Default for TutorialParams {
    fn default() -> Self {
        Self {
            gain: FloatParam::new(
                "Gain",
                1.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 2.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(50.0)), // 50 ms smoothing
        }
    }
}

struct TutorialPlugin {
    params: Arc<TutorialParams>,
}

impl Default for TutorialPlugin {
    fn default() -> Self {
        Self {
            params: Arc::new(TutorialParams::default()),
        }
    }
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
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        // Read the smoothed gain once per block.
        let gain = self.params.gain.smoothed.next();

        // Apply gain to every channel.
        for channel in buffer.as_slice() {
            for sample in channel.iter_mut() {
                *sample *= gain;
            }
        }

        ProcessStatus::Normal
    }

    fn deactivate(&mut self) {}
}

impl ClapPlugin for TutorialPlugin {
    const CLAP_ID: &'static str = "com.tutorial.plugin";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("A simple gain plugin");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] =
        &[ClapFeature::AudioEffect, ClapFeature::Utility];
}

nice_export_clap!(TutorialPlugin);
