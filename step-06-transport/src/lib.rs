use nice_plug::params::smoothing::SmoothingStyle;
use nice_plug::prelude::*;
use nice_plug::wrapper::clap::ClapPlugin;
use nice_plug::wrapper::clap::features::ClapFeature;
use std::f32::consts::PI;
use std::num::NonZeroU32;
use std::sync::Arc;

/// Plugin parameters.
#[derive(Params)]
struct TutorialParams {
    /// Input gain: 0.0 = silence, 1.0 = unity, 2.0 = +6 dB.
    #[id = "gain"]
    gain: FloatParam,

    /// Low-pass filter cutoff frequency in Hz (20 Hz – 20 kHz).
    #[id = "cutoff"]
    cutoff: FloatParam,

    /// When enabled, the filter cutoff sweeps with the transport position.
    #[id = "sync_to_transport"]
    sync_to_transport: BoolParam,
}

impl Default for TutorialParams {
    fn default() -> Self {
        Self {
            gain: FloatParam::new("Gain", 1.0, FloatRange::Linear { min: 0.0, max: 2.0 })
                .with_smoother(SmoothingStyle::Linear(50.0)),
            cutoff: FloatParam::new(
                "Cutoff",
                1000.0,
                FloatRange::Skewed {
                    min: 20.0,
                    max: 20000.0,
                    factor: 2.0,
                },
            )
            .with_smoother(SmoothingStyle::Linear(50.0)),
            sync_to_transport: BoolParam::new("Sync to Transport", false),
        }
    }
}

/// One-pole low-pass filter state.
struct LowPassFilter {
    prev_out: f32,
    alpha: f32,
}

impl LowPassFilter {
    fn new(sample_rate: f32, cutoff_hz: f32) -> Self {
        let dt = 1.0 / sample_rate;
        let rc = 1.0 / (2.0 * PI * cutoff_hz);
        let alpha = dt / (dt + rc);
        Self {
            prev_out: 0.0,
            alpha,
        }
    }

    fn set_cutoff(&mut self, sample_rate: f32, cutoff_hz: f32) {
        let dt = 1.0 / sample_rate;
        let rc = 1.0 / (2.0 * PI * cutoff_hz);
        self.alpha = dt / (dt + rc);
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        self.prev_out = self.alpha * input + (1.0 - self.alpha) * self.prev_out;
        self.prev_out
    }
}

struct TutorialPlugin {
    params: Arc<TutorialParams>,
    filters: [LowPassFilter; 2],
    sample_rate: f32,
}

impl Default for TutorialPlugin {
    fn default() -> Self {
        Self {
            params: Arc::new(TutorialParams::default()),
            filters: [
                LowPassFilter::new(44100.0_f32, 1000.0),
                LowPassFilter::new(44100.0_f32, 1000.0),
            ],
            sample_rate: 44100.0_f32,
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
        buffer_config: &BufferConfig,
        _context: &mut impl ActivateContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate;
        for filter in &mut self.filters {
            filter.set_cutoff(self.sample_rate, self.params.cutoff.smoothed.next());
        }
        true
    }

    fn reset(&mut self) {
        for filter in &mut self.filters {
            filter.prev_out = 0.0;
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        // Read transport info from the host.
        let transport = context.transport();
        let playing = transport.playing;
        let _tempo = transport.tempo.unwrap_or(120.0);
        let pos_beats = transport.pos_beats.unwrap_or(0.0);

        // Read smoothed parameters once per block.
        let gain = self.params.gain.smoothed.next();
        let cutoff = self.params.cutoff.smoothed.next();
        let sync = self.params.sync_to_transport.value();

        // When sync is enabled, modulate the cutoff based on beat position.
        // This creates a simple transport-synced filter sweep.
        let effective_cutoff = if sync && playing {
            // Sweep cutoff between 200 Hz and 8000 Hz over 4 beats.
            let phase = (pos_beats % 4.0) / 4.0;
            // sweep_cutoff
            200.0_f32 + phase as f32 * (8000.0_f32 - 200.0_f32)
        } else {
            cutoff
        };

        for filter in &mut self.filters {
            filter.set_cutoff(self.sample_rate, effective_cutoff);
        }

        let channels = buffer.as_slice();
        for (channel_idx, channel) in channels.iter_mut().enumerate() {
            if channel_idx >= self.filters.len() {
                break;
            }
            for sample in channel.iter_mut() {
                let filtered = self.filters[channel_idx].process(*sample);
                *sample = filtered * gain;
            }
        }

        ProcessStatus::Normal
    }

    fn deactivate(&mut self) {}
}

impl ClapPlugin for TutorialPlugin {
    const CLAP_ID: &'static str = "com.tutorial.plugin";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Transport-synced filter");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Utility,
        ClapFeature::Filter,
    ];
}

nice_export_clap!(TutorialPlugin);
