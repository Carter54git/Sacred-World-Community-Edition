//! The game's sound (#701): Ogg Opus files, as the converter's `build` writes them, which Kira's
//! own decoders do not read. A file is decoded whole, as Kira decodes its static sounds, by
//! Symphonia with libopus registered (`symphonia-adapter-libopus`), into the sound that
//! `bevy_kira_audio` plays; the Ogg demuxer and the decoder drop the encoder's delay at the start
//! and the padding at the end, so that a sound keeps its length. The movies' sound takes the same
//! decoder ([`Sound`]).

use std::io::{self, Cursor};

use bevy::asset::io::Reader;
use bevy::asset::{AssetApp, AssetLoader, LoadContext};
use bevy::prelude::*;
use bevy_kira_audio::AudioSource;
use kira::Frame;
use kira::sound::static_sound::{StaticSoundData, StaticSoundSettings};
use symphonia::core::codecs::audio::{AudioCodecParameters, AudioDecoder};
use symphonia::core::codecs::registry::CodecRegistry;
use symphonia::core::formats::TrackType;
use symphonia::core::formats::probe::Hint;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::packet::Packet;
use symphonia_adapter_libopus::OpusDecoder;

/// The loader of the `.opus` files.
#[derive(Default, TypePath)]
pub struct OpusLoader;

impl AssetLoader for OpusLoader {
    type Asset = AudioSource;
    type Settings = ();
    type Error = io::Error;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        _context: &mut LoadContext<'_>,
    ) -> io::Result<AudioSource> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        // Long ambience and music must not hold the game thread while libopus
        // decodes an entire track. Keep tiny effects on the low-latency path.
        #[cfg(target_arch = "wasm32")]
        if bytes.len() >= 48 * 1024
            && let Some(sound) = browser::decode_track(&bytes).await
        {
            return Ok(AudioSource { sound });
        }
        Ok(AudioSource {
            sound: decode(bytes)?,
        })
    }

    fn extensions(&self) -> &[&str] {
        &[opensacred_data::sound::EXTENSION]
    }
}

/// The frames of an Ogg Opus file, at its sample rate; a mono file's in both channels, as Kira
/// gives a mono file's.
pub fn decode(bytes: Vec<u8>) -> io::Result<StaticSoundData> {
    let source = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("ogg");
    let mut format = symphonia::default::get_probe()
        .probe(&hint, source, Default::default(), Default::default())
        .map_err(io::Error::other)?;
    let params = format
        .default_track(TrackType::Audio)
        .and_then(|track| track.codec_params.as_ref())
        .and_then(|params| params.audio())
        .cloned()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no audio track"))?;
    let mut sound = Sound::new(&params)?;
    while let Some(packet) = format.next_packet().map_err(io::Error::other)? {
        sound.decode(&packet)?;
    }
    Ok(sound.data())
}

/// A track's Opus packets decoded one by one into Kira's frames: an Ogg Opus file's, or a movie's
/// sound (`movies`).
pub struct Sound {
    decoder: Box<dyn AudioDecoder>,
    sample_rate: u32,
    frames: Vec<Frame>,
    samples: Vec<f32>,
}

impl Sound {
    /// The decoder of the track of `params`, libopus registered.
    pub fn new(params: &AudioCodecParameters) -> io::Result<Self> {
        let mut codecs = CodecRegistry::new();
        codecs.register_audio_decoder::<OpusDecoder>();
        let decoder = codecs
            .make_audio_decoder(params, &Default::default())
            .map_err(io::Error::other)?;
        Ok(Self {
            decoder,
            sample_rate: 48_000,
            frames: Vec::new(),
            samples: Vec::new(),
        })
    }

    /// Decodes the track's next `packet`.
    pub fn decode(&mut self, packet: &Packet) -> io::Result<()> {
        let decoded = self.decoder.decode(packet).map_err(io::Error::other)?;
        self.sample_rate = decoded.spec().rate();
        let channels = decoded.spec().channels().count();
        self.samples.resize(decoded.samples_interleaved(), 0.0f32);
        decoded.copy_to_slice_interleaved(&mut self.samples);
        match channels {
            1 => self
                .frames
                .extend(self.samples.iter().map(|&s| Frame::from_mono(s))),
            n => self
                .frames
                .extend(self.samples.chunks_exact(n).map(|c| Frame::new(c[0], c[1]))),
        }
        Ok(())
    }

    /// The frames decoded, at the track's sample rate.
    pub fn data(self) -> StaticSoundData {
        StaticSoundData {
            sample_rate: self.sample_rate,
            frames: self.frames.into(),
            settings: StaticSoundSettings::default(),
            slice: None,
        }
    }
}

/// Registers the loader of the `.opus` files.
pub struct OpusPlugin;

impl Plugin for OpusPlugin {
    fn build(&self, app: &mut App) {
        app.register_asset_loader(OpusLoader);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tests/sound/tone.opus`: half a second of a tone of 440 Hz, stereo, that FFmpeg's libopus
    /// encoded at 24 kbit/s.
    #[test]
    fn an_ogg_opus_file_decodes_to_its_length() {
        let path = opensacred_locate::checkout()
            .join("crates/opensacred-game")
            .join("tests/sound/tone.opus");
        let sound = decode(std::fs::read(path).unwrap()).unwrap();
        assert_eq!(sound.sample_rate, 48_000);
        assert_eq!(sound.frames.len(), 24_000);
        let peak = sound
            .frames
            .iter()
            .map(|f| f.left.abs().max(f.right.abs()))
            .fold(0.0, f32::max);
        // FFmpeg's sine is at an eighth of the full scale, made stereo 3 dB lower.
        assert!((0.08..0.1).contains(&peak), "{peak}");
        assert!(decode(b"OggS but not".to_vec()).is_err());
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::{Frame, StaticSoundData, StaticSoundSettings};
    use js_sys::{Array, Float32Array, Uint8Array};
    use std::sync::Arc;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(catch, js_name = sacredDecodeOpus)]
        async fn decode_opus(data: Uint8Array) -> Result<JsValue, JsValue>;
        #[wasm_bindgen(catch, js_name = sacredAudioYield)]
        async fn yield_audio() -> Result<JsValue, JsValue>;
    }

    /// The frames of a track handled at a time.
    const BLOCK: u32 = 16384;
    /// The room of a shared slice's counts, in frames, with some to spare.
    const SLICE_HEAD: usize = 16;
    /// The work on a track in one frame of the game, in milliseconds.
    const STEP: u128 = 2;

    /// Gives the thread back to the game once a step's time is over.
    struct Pace(web_time::Instant);

    impl Pace {
        fn new() -> Self {
            Self(web_time::Instant::now())
        }

        async fn step(&mut self) {
            if self.0.elapsed().as_millis() >= STEP {
                // Never refused: the page's function only waits.
                let _ = yield_audio().await;
                self.0 = web_time::Instant::now();
            }
        }
    }

    pub(super) async fn decode_track(bytes: &[u8]) -> Option<StaticSoundData> {
        // A private copy is required: Web Audio detaches its input buffer.
        let result = decode_opus(Uint8Array::from(bytes)).await.ok()?;
        let channels = result.dyn_into::<Array>().ok()?;
        let left = channels.get(0).dyn_into::<Float32Array>().ok()?;
        let right = channels.get(1).dyn_into::<Float32Array>().ok()?;
        let len = left.length();
        if len == 0 || right.length() != len {
            return None;
        }
        // Kira plays from one shared slice. Memory new to the module costs as it is first
        // written, so a track's is touched a step at a time and given back, for the slice to take
        // it whole at once; the slice is then filled in place, with no second copy of the track.
        let count = len as usize;
        let mut pace = Pace::new();
        let mut touched = Vec::with_capacity(count + SLICE_HEAD);
        while touched.len() < count {
            let more = (count - touched.len()).min(BLOCK as usize);
            touched.extend(std::iter::repeat_n(Frame::ZERO, more));
            pace.step().await;
        }
        drop(touched);
        let mut frames: Arc<[Frame]> = std::iter::repeat_n(Frame::ZERO, count).collect();
        let mut l = vec![0.0; BLOCK as usize];
        let mut r = vec![0.0; BLOCK as usize];
        for pos in (0..len).step_by(BLOCK as usize) {
            pace.step().await;
            let end = pos.saturating_add(BLOCK).min(len);
            let n = (end - pos) as usize;
            left.subarray(pos, end).copy_to(&mut l[..n]);
            right.subarray(pos, end).copy_to(&mut r[..n]);
            let block = &mut Arc::get_mut(&mut frames)?[pos as usize..end as usize];
            for (frame, (&l, &r)) in block.iter_mut().zip(l.iter().zip(&r)) {
                *frame = Frame::new(l, r);
            }
        }
        Some(StaticSoundData {
            sample_rate: 48_000,
            frames,
            settings: StaticSoundSettings::default(),
            slice: None,
        })
    }
}
