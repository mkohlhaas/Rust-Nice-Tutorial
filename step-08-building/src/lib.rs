//! Step 8: Building & installing
//!
//! This is the complete plugin with egui GUI (same as step-07).
//! This step documents how to build, package, and install the CLAP plugin for Carla.
//!
//! # Building
//!
//! ```bash
//! cargo build --release
//! ```
//!
//! This produces `target/release/libstep_08_building.so`.
//!
//! # Packaging as a CLAP bundle
//!
//! On Linux, a CLAP plugin is a directory bundle:
//! ```
//! My Plugin.clap/
//!   Contents/
//!     My Plugin.clap          # the compiled .so file (renamed)
//! ```
//!
//! Create the bundle:
//! ```bash
//! PLUGIN_NAME="Tutorial Plugin"
//! BUNDLE_DIR="$HOME/.clap/${PLUGIN_NAME}.clap"
//! mkdir -p "${BUNDLE_DIR}/Contents"
//! cp target/release/libstep_08_building.so "${BUNDLE_DIR}/Contents/${PLUGIN_NAME}.clap"
//! ```
//!
//! # Installing for Carla
//!
//! Carla scans `~/.clap/` automatically. After copying the bundle there:
//! 1. Open Carla
//! 2. Click the plugin rack's "+" button or "Add Plugin"
//! 3. Scan for new plugins (Carla should auto-detect)
//! 4. "Tutorial Plugin" should appear under "Tutorial" vendor
//! 5. Drag it into the rack
//!
//! # Testing
//!
//! - Load the plugin in Carla
//! - Adjust the Gain and Cutoff sliders in the plugin window
//! - Automate parameters from Carla's modulation/automation panel
//! - Save a Carla project with the plugin — presets persist across sessions
//!
//! # Notes
//!
//! - The `.clap` file inside `Contents/` must match the bundle directory name
//!   (minus the `.clap` extension) for some hosts.
//! - On first load, Carla may need to rescan its plugin database.
//! - If the plugin doesn't appear, run Carla from a terminal to see scan errors.

use nice_plug::prelude::*;
use nice_plug::wrapper::clap::features::ClapFeature;
use nice_plug::wrapper::clap::ClapPlugin;
use nice_plug::params::smoothing::SmoothingStyle;
use nice_plug_egui::{
    create_egui_editor, EguiEditorState, NiceEguiApp, RepaintNotifier, widgets::ParamSlider,
};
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
    /// The editor type — `EguiEditor<TutorialGuiApp>` wraps our egui GUI.
    type Editor = nice_plug_egui::EguiEditor<TutorialGuiApp>;

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    /// Return the editor so the host can open a plugin window.
    fn editor(
        &mut self,
        _async_executor: nice_plug::context::gui::AsyncExecutor<Self>,
    ) -> Option<Self::Editor> {
        create_egui_editor(
            EguiEditorState::from_size(
                nice_plug::editor::dpi::LogicalSize::new(600.0_f64, 400.0_f64),
                1.0,
            ),
            RepaintNotifier::new(),
            Default::default(),
            TutorialGuiApp {
                params: self.params.clone(),
                gui_context: None,
            },
        )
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
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let gain = self.params.gain.smoothed.next();
        let cutoff = self.params.cutoff.smoothed.next();

        for filter in &mut self.filters {
            filter.set_cutoff(self.sample_rate, cutoff);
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
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Gain + filter with egui GUI");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] =
        &[ClapFeature::AudioEffect, ClapFeature::Utility, ClapFeature::Filter];
}

/// The egui GUI application.
struct TutorialGuiApp {
    params: Arc<TutorialParams>,
    gui_context: Option<nice_plug::context::gui::GuiContext>,
}

impl NiceEguiApp for TutorialGuiApp {
    fn build(
        &mut self,
        egui_ctx: egui::Context,
        nice_gui_ctx: nice_plug::context::gui::GuiContext,
        _frame: &mut nice_plug_egui::Frame,
    ) -> Result<(), baseview::HandlerError> {
        // Register a system font so text labels render instead of boxes
        if let Ok(font_data) = std::fs::read("/usr/share/fonts/liberation/LiberationSans-Regular.ttf") {
            let mut fonts = egui::FontDefinitions::default();
            let font_data: &'static [u8] = Box::leak(font_data.into_boxed_slice());
            fonts.font_data.insert(
                "liberation_sans".to_owned(),
                egui::FontData::from_static(font_data).into(),
            );
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .insert(0, "liberation_sans".to_owned());
            egui_ctx.set_fonts(fonts);
        }
        self.gui_context = Some(nice_gui_ctx);
        Ok(())
    }

    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut nice_plug_egui::Frame,
    ) {
        let Some(gui_context) = &self.gui_context else {
            return;
        };
        let setter = gui_context.param_setter();

        ui.heading("Tutorial Plugin");

        // Gain slider with explicit label
        ui.label("Gain:");
        ui.add(ParamSlider::for_param(&self.params.gain, &setter).with_width(300.0));

        ui.separator();

        // Cutoff slider with explicit label
        ui.label("Cutoff:");
        ui.add(ParamSlider::for_param(&self.params.cutoff, &setter).with_width(300.0));
    }
}

nice_export_clap!(TutorialPlugin);
