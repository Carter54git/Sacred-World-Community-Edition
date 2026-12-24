//! `sound` subcommand: `PAK/sound.pak`, `PAK/sndProfiles.pak`, `mp3/` and the sound names of
//! `Sacred.exe` → `<out>/sound/` (docs/02 §10; the format is [`opensacred_data::sound`]): FLAC
//! masters, encoded by FFmpeg ([`crate::ffmpeg`]) bit-exactly, so that a rerun gives the same
//! files. A WAV sample becomes lossless FLAC; an MP3 sample and the music are decoded from their
//! first frame into 16-bit FLAC, which keeps what the MP3 decoder gives (#697).
//!
//! `build` encodes each master into Ogg Opus for the game ([`encode_opus`], #701), kept within
//! full scale as the game decodes it (#4004), and copies `sound.ron`, which names the files by the
//! samples' ids and the music's names alone (#827).

use std::collections::HashMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use opensacred_data::sound::{
    INDEX, MASTER_EXTENSION, Music, Profile, Sound, SoundName, sample_file,
};
use opensacred_formats::sound::{Profiles, Sample, SoundPak, mp3_first_frame};
use rayon::prelude::*;
use symphonia::core::codecs::registry::CodecRegistry;
use symphonia::core::formats::TrackType;
use symphonia::core::formats::probe::Hint;
use symphonia::core::io::MediaSourceStream;
use symphonia_adapter_libopus::OpusDecoder;

use crate::ffmpeg;
use crate::verify::read_game_file;

/// FFmpeg's arguments for a WAV on stdin to FLAC on stdout, without metadata or encoder tags.
const FLAC: [&str; 16] = [
    "-f",
    "wav",
    "-i",
    "pipe:0",
    "-map_metadata",
    "-1",
    "-fflags",
    "+bitexact",
    "-flags:a",
    "+bitexact",
    "-compression_level",
    "8",
    "-f",
    "flac",
    "-y",
    "pipe:1",
];

/// FFmpeg's arguments for an MP3 on stdin, from its first frame, to 16-bit FLAC on stdout.
const MP3_FLAC: [&str; 18] = [
    "-f",
    "mp3",
    "-i",
    "pipe:0",
    "-map_metadata",
    "-1",
    "-fflags",
    "+bitexact",
    "-flags:a",
    "+bitexact",
    "-sample_fmt",
    "s16",
    "-compression_level",
    "8",
    "-f",
    "flac",
    "-y",
    "pipe:1",
];

/// The bitrates of the game's Opus (#701, docs/decisions/sound.md, "Sound in Ogg Opus"): a sample's
/// mono and stereo, at least the 48 to 96 kbit/s of the MP3 samples but for 72 of 128; the music's,
/// at the MP3s' 256 kbit/s.
const SAMPLE_BITRATES: [&str; 2] = ["96k", "128k"];
const MUSIC_BITRATES: [&str; 2] = ["128k", "256k"];

pub fn output_dir(out: &Path) -> PathBuf {
    out.join("sound")
}

/// FFmpeg's arguments for a FLAC on stdin to its 16-bit samples, raw, at its own rate, on stdout.
const FLAC_PCM: [&str; 16] = [
    "-f",
    "flac",
    "-i",
    "pipe:0",
    "-map_metadata",
    "-1",
    "-fflags",
    "+bitexact",
    "-flags:a",
    "+bitexact",
    "-f",
    "s16le",
    "-c:a",
    "pcm_s16le",
    "-y",
    "pipe:1",
];

/// How many times a sound whose Opus overshoots full scale is encoded again, each time lower by
/// the overshoot and a little more, aiming at `AIM` of full scale: an encoding at another level
/// overshoots by a few hundredths more or less (#4004). Then `HALVINGS` encodings between the
/// highest gain found within full scale and the lowest found past it keep the highest within.
const TRIES: usize = 16;
const AIM: f32 = 0.98;
const HALVINGS: usize = 4;

/// The stream's info of the FLAC stream `flac`, its first metadata block.
fn stream_info(flac: &[u8]) -> Result<&[u8]> {
    if flac.get(..4) != Some(b"fLaC") || flac.get(4).map(|b| b & 0x7F) != Some(0) {
        bail!("not a FLAC stream that begins with its STREAMINFO");
    }
    flac.get(..21).context("a FLAC stream cut short")
}

/// The channels of the FLAC stream `flac`, from its first metadata block, the stream's info.
fn flac_channels(flac: &[u8]) -> Result<u8> {
    // After the sample rate's 20 bits, at the byte 18 of the stream, 3 bits of channels less one.
    let byte = stream_info(flac)?[20];
    Ok(((byte >> 1) & 0x07) + 1)
}

/// The sample rate of the FLAC stream `flac`: the 20 bits from the byte 18 of the stream.
fn flac_rate(flac: &[u8]) -> Result<u32> {
    let info = stream_info(flac)?;
    Ok(u32::from(info[18]) << 12 | u32::from(info[19]) << 4 | u32::from(info[20]) >> 4)
}

/// FFmpeg's arguments for the sound of the input `input` on stdin to Ogg Opus at 48 kHz and
/// `bitrate` on stdout.
fn opus_args<'a>(input: &[&'a str], bitrate: &'a str) -> Vec<&'a str> {
    let mut args = input.to_vec();
    args.extend([
        "-i",
        "pipe:0",
        "-map_metadata",
        "-1",
        "-fflags",
        "+bitexact",
        "-flags:a",
        "+bitexact",
        "-ar",
        "48000",
        "-c:a",
        "libopus",
        "-b:a",
        bitrate,
        "-f",
        "ogg",
        "-y",
        "pipe:1",
    ]);
    args
}

/// The Ogg Opus file of the sound whose master is the FLAC `flac` (`build`, #701): FFmpeg's
/// libopus at 48 kHz, at the bitrate of a music file or of a sample and of its channels. Opus's
/// decoding of a master that touches full scale overshoots it (by up to 4.1 dB among the samples,
/// a quarter of which overshoot), which the game's sound then clips at the highest volume
/// (#4004): such a sound is encoded again from its master's samples [`lowered`] whole by the
/// overshoot, until the game's decoder gives it within full scale ([`opus_peak`]), at the highest
/// gain found so, its waveform the master's (#4007; docs/decisions/sound.md, "Sounds kept within
/// full scale").
pub fn encode_opus(flac: &[u8], music: bool, what: &str) -> Result<Vec<u8>> {
    let [mono, stereo] = if music {
        MUSIC_BITRATES
    } else {
        SAMPLE_BITRATES
    };
    let channels = flac_channels(flac).with_context(|| what.to_owned())?;
    let bitrate = if channels == 1 { mono } else { stereo };
    let opus = ffmpeg::pipe(&opus_args(&["-f", "flac"], bitrate), flac, what)?;
    let mut peak = opus_peak(&opus).with_context(|| format!("{what}: its Opus"))?;
    if peak <= 1.0 {
        return Ok(opus);
    }
    let rate = flac_rate(flac).with_context(|| what.to_owned())?;
    let (rate_arg, channels_arg) = (rate.to_string(), channels.to_string());
    let input = ["-f", "s16le", "-ar", &rate_arg, "-ac", &channels_arg];
    let pcm = ffmpeg::pipe(&FLAC_PCM, flac, what)?;
    let encode = |gain: f32| -> Result<(Vec<u8>, f32)> {
        let opus = ffmpeg::pipe(&opus_args(&input, bitrate), &lowered(&pcm, gain), what)?;
        let peak = opus_peak(&opus).with_context(|| format!("{what}: its Opus"))?;
        Ok((opus, peak))
    };
    // The lowest gain found past full scale, and the highest within it with its Opus.
    let (mut past, mut gain) = (1.0f32, 1.0f32);
    let mut within = None;
    for _ in 0..TRIES {
        gain *= AIM / peak;
        let (opus, found) = encode(gain)?;
        if found <= 1.0 {
            within = Some((gain, opus));
            break;
        }
        (past, peak) = (gain, found);
    }
    let Some((mut gain, mut opus)) = within else {
        bail!("{what}: its Opus still overshoots full scale to {peak} after {TRIES} encodings");
    };
    for _ in 0..HALVINGS {
        let between = (gain + past) / 2.0;
        let (tried, found) = encode(between)?;
        if found <= 1.0 {
            (gain, opus) = (between, tried);
        } else {
            past = between;
        }
    }
    Ok(opus)
}

/// The 16-bit samples `pcm` at `gain`, below 1, rounded.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a sample lowered stays within the 16 bits it came from"
)]
fn lowered(pcm: &[u8], gain: f32) -> Vec<u8> {
    pcm.as_chunks::<2>()
        .0
        .iter()
        .flat_map(|&bytes| {
            let sample = f32::from(i16::from_le_bytes(bytes));
            ((sample * gain).round() as i16).to_le_bytes()
        })
        .collect()
}

/// The highest magnitude of the samples of the Ogg Opus file `opus` as the game decodes it
/// (`opensacred-game`'s `opus`: Symphonia, libopus registered), where full scale is 1.
pub fn opus_peak(opus: &[u8]) -> Result<f32> {
    let source = MediaSourceStream::new(Box::new(Cursor::new(opus.to_vec())), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("ogg");
    let mut format = symphonia::default::get_probe()
        .probe(&hint, source, Default::default(), Default::default())
        .context("reading the Ogg stream")?;
    let params = format
        .default_track(TrackType::Audio)
        .and_then(|track| track.codec_params.as_ref())
        .and_then(|params| params.audio())
        .cloned()
        .context("no audio track")?;
    let mut codecs = CodecRegistry::new();
    codecs.register_audio_decoder::<OpusDecoder>();
    let mut decoder = codecs
        .make_audio_decoder(&params, &Default::default())
        .context("no Opus decoder")?;
    let mut samples = Vec::new();
    let mut peak = 0.0f32;
    while let Some(packet) = format.next_packet().context("reading a packet")? {
        let decoded = decoder.decode(&packet).context("decoding a packet")?;
        samples.resize(decoded.samples_interleaved(), 0.0f32);
        decoded.copy_to_slice_interleaved(&mut samples);
        peak = samples
            .iter()
            .fold(peak, |peak, sample| peak.max(sample.abs()));
    }
    Ok(peak)
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// The samples from a WAV and from an MP3, all FLAC now.
    pub flac: usize,
    pub mp3: usize,
    pub profiles: usize,
    pub music: usize,
    /// Music files written from their first frame, the bytes before it dropped.
    pub music_trimmed: usize,
    pub bytes: u64,
}

/// Converts every sample, or for a non-empty `only` the samples with these ids, the profiles
/// and the music.
pub fn convert(game_dir: &Path, out: &Path, only: &[usize]) -> Result<Summary> {
    let sound = read_game_file(&game_dir.join("PAK/sound.pak"))?;
    let profiles = read_game_file(&game_dir.join("PAK/sndProfiles.pak"))?;
    let pak = SoundPak::parse(&sound).context("PAK/sound.pak")?;
    let profiles = Profiles::parse(&profiles).context("PAK/sndProfiles.pak")?;
    let exe = read_game_file(&game_dir.join("Sacred.exe"))?;
    let names: Vec<SoundName> = opensacred_formats::sound::names(&exe)
        .context("Sacred.exe")?
        .iter()
        .map(|n| SoundName {
            id: n.id,
            name: n.name.to_owned(),
        })
        .collect();
    // Each name's id: the names are distinct, though two ids have two names each.
    let mut ids_by_name = HashMap::new();
    for n in &names {
        ids_by_name.entry(n.name.as_str()).or_insert(n.id);
    }
    let dir = output_dir(out);
    fs::create_dir_all(dir.join("samples")).context("creating the samples directory")?;
    fs::create_dir_all(dir.join("music")).context("creating the music directory")?;

    let ids: Vec<usize> = pak
        .ids()
        .filter(|id| only.is_empty() || only.contains(id))
        .collect();
    let converted = ids
        .par_iter()
        .map(|&slot| {
            let what = format!("PAK/sound.pak sample {slot}");
            let bytes = match pak.get(slot).context(what.clone())? {
                Some(Sample::Wav { data, .. }) => ffmpeg::pipe(&FLAC, data, &what)?,
                // Decoded from the first frame: the zeros some records carry before it are left
                // out (#354, docs/decisions/sound.md, "MP3 samples from their first frame").
                Some(Sample::Mp3 { data, lead }) => ffmpeg::pipe(&MP3_FLAC, &data[lead..], &what)?,
                None => unreachable!("ids() lists used slots"),
            };
            let id = u32::try_from(slot).context("sample id")?;
            let path = dir.join(sample_file(id, MASTER_EXTENSION));
            fs::write(&path, &bytes).with_context(|| format!("writing {}", path.display()))?;
            Ok((slot, id, bytes.len()))
        })
        .collect::<Result<Vec<_>>>()?;

    let mut summary = Summary::default();
    let mut samples = Vec::with_capacity(converted.len());
    for (slot, id, len) in converted {
        let mp3 = pak
            .get(slot)
            .ok()
            .flatten()
            .is_some_and(|sample| matches!(sample, Sample::Mp3 { .. }));
        if mp3 {
            summary.mp3 += 1;
        } else {
            summary.flac += 1;
        }
        summary.bytes += u64::try_from(len).unwrap_or(0);
        samples.push(id);
    }

    let mut list = Vec::new();
    for slot in 0..profiles.len() {
        let Some(profile) = profiles
            .get(slot)
            .with_context(|| format!("PAK/sndProfiles.pak slot {slot}"))?
        else {
            continue;
        };
        list.push(Profile {
            slot: u32::try_from(slot).context("profile slot")?,
            name: profile.name.iter().map(|&b| char::from(b)).collect(),
            groups: profile
                .groups
                .iter()
                .map(|g| g.iter().map(|&id| u32::from(id)).collect())
                .collect(),
        });
    }
    summary.profiles = list.len();

    let mut music = Vec::new();
    let source = game_dir.join("mp3");
    let mut files: Vec<_> = fs::read_dir(&source)
        .with_context(|| format!("reading {}", source.display()))?
        .map(|entry| entry.map(|e| e.file_name()))
        .collect::<Result<_, _>>()
        .with_context(|| format!("reading {}", source.display()))?;
    files.sort();
    for name in files {
        let name = name.to_string_lossy().into_owned();
        let Some(stem) = name
            .len()
            .checked_sub(4)
            .filter(|&n| {
                name.get(n..)
                    .is_some_and(|e| e.eq_ignore_ascii_case(".mp3"))
            })
            .and_then(|n| name.get(..n))
        else {
            continue;
        };
        let id = ids_by_name
            .get(format!("SOUND_FX_{}", stem.to_ascii_uppercase()).as_str())
            .copied();
        let data = read_game_file(&source.join(&name))?;
        // The zeros or junk before the first frame of 154 files are dropped (#367,
        // docs/decisions/sound.md, "Music files from their first frame").
        let start = mp3_first_frame(&data)
            .with_context(|| format!("mp3/{name}: no MPEG-1 Layer III frame"))?;
        if start > 0 {
            summary.music_trimmed += 1;
        }
        let stem = stem.to_owned();
        music.push((id, stem, name, start, data));
    }
    // Decoded from the first frame into FLAC (#697).
    let decoded = music
        .par_iter()
        .map(|(id, stem, name, start, data)| {
            let music = Music {
                id: *id,
                name: stem.clone(),
            };
            let flac = ffmpeg::pipe(&MP3_FLAC, &data[*start..], &format!("mp3/{name}"))?;
            let path = dir.join(music.file(MASTER_EXTENSION));
            fs::write(&path, &flac).with_context(|| format!("writing {}", path.display()))?;
            Ok((music, flac.len()))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut music = Vec::with_capacity(decoded.len());
    for (entry, len) in decoded {
        summary.bytes += u64::try_from(len).unwrap_or(0);
        music.push(entry);
    }
    summary.music = music.len();

    let index = Sound {
        samples,
        profiles: list,
        music,
        names,
    };
    let text =
        ron::ser::to_string_pretty(&index, crate::utf8::pretty()).context("writing sound.ron")?;
    let path = dir.join(INDEX);
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::scratch_dir;

    /// A FLAC of a second of a tone, mono and stereo, becomes Ogg Opus at its bitrate that FFmpeg
    /// decodes back to the same length at 48 kHz.
    #[test]
    #[ignore = "needs FFmpeg"]
    fn a_master_becomes_ogg_opus_of_its_length() {
        let tone = |channels: &str| {
            let args = [
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:sample_rate=44100:duration=1",
                "-ac",
                channels,
                "-f",
                "flac",
                "pipe:1",
            ];
            ffmpeg::pipe(&args, &[], "a tone").unwrap()
        };
        for (channels, count) in [("1", 1), ("2", 2)] {
            let flac = tone(channels);
            assert_eq!(flac_channels(&flac).unwrap(), count);
            let opus = encode_opus(&flac, false, "a tone").unwrap();
            assert_eq!(&opus[..4], b"OggS");
            let pcm = ffmpeg::pipe(
                &["-i", "pipe:0", "-f", "s16le", "-ac", "1", "pipe:1"],
                &opus,
                "the tone's Opus",
            )
            .unwrap();
            assert_eq!(pcm.len(), 2 * 48_000, "{channels} channels");
        }
        assert!(flac_channels(b"RIFF").is_err());
    }

    /// A master that touches full scale, which Opus's decoding overshoots, is encoded again
    /// lower until the game's decoder gives it within full scale (#4004); a quieter one keeps
    /// its level.
    #[test]
    #[ignore = "needs FFmpeg"]
    fn a_sound_stays_within_full_scale_as_the_game_decodes_it() {
        let tone = |filter: &str| {
            let args = [
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=1000:sample_rate=22050:duration=1",
                "-af",
                filter,
                "-c:a",
                "flac",
                "-sample_fmt",
                "s16",
                "-f",
                "flac",
                "pipe:1",
            ];
            ffmpeg::pipe(&args, &[], "a tone").unwrap()
        };
        // Driven 18 dB past full scale, clipped flat as the loudest samples are.
        let clipped = tone("volume=64");
        assert_eq!(flac_rate(&clipped).unwrap(), 22_050);
        let plain = ffmpeg::pipe(&opus_args(&["-f", "flac"], "96k"), &clipped, "the tone").unwrap();
        assert!(
            opus_peak(&plain).unwrap() > 1.0,
            "the plain encoding overshoots"
        );
        let kept = encode_opus(&clipped, false, "the clipped tone").unwrap();
        let peak = opus_peak(&kept).unwrap();
        assert!((0.9..=1.0).contains(&peak), "{peak}");
        // An eighth of full scale: one encoding, its level kept.
        let quiet = encode_opus(&tone("volume=1"), false, "the quiet tone").unwrap();
        let peak = opus_peak(&quiet).unwrap();
        assert!((0.1..0.15).contains(&peak), "{peak}");
    }

    /// A FLAC stream's rate and channels from its STREAMINFO; samples lowered and rounded; the
    /// peak of an Ogg Opus file as the game decodes it.
    #[test]
    fn the_masters_info_the_samples_lowered_and_an_opus_files_peak() {
        let mut flac = b"fLaC\x00\x00\x00\x22".to_vec();
        flac.extend([0u8; 10]);
        // 44,100 Hz (0x0AC44), stereo (1 in the 3 bits after it), 16 bits.
        flac.extend([0x0A, 0xC4, 0x42, 0xF0]);
        assert_eq!(flac_rate(&flac).unwrap(), 44_100);
        assert_eq!(flac_channels(&flac).unwrap(), 2);
        assert!(flac_rate(&flac[..19]).is_err());
        let pcm: Vec<u8> = [32_767i16, -32_768, 3, -3]
            .iter()
            .flat_map(|s| s.to_le_bytes())
            .collect();
        let half: Vec<i16> = lowered(&pcm, 0.5)
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&b| i16::from_le_bytes(b))
            .collect();
        assert_eq!(half, [16_384, -16_384, 2, -2]);
        // The game's tone: an eighth of full scale, made stereo 3 dB lower.
        let tone = crate::testing::repo_root().join("crates/opensacred-game/tests/sound/tone.opus");
        let peak = opus_peak(&fs::read(tone).unwrap()).unwrap();
        assert!((0.08..0.1).contains(&peak), "{peak}");
        assert!(opus_peak(b"OggS but not").is_err());
    }

    /// A PCM, an IMA ADPCM and an MP3 sample become FLAC that FFmpeg decodes to the PCM it
    /// decodes the original to, the MP3 from its first frame as 16 bits; so does the music; a
    /// second run writes the same bytes.
    #[test]
    #[ignore = "needs the game files in OriginalGame/ and FFmpeg"]
    fn samples_convert_losslessly_and_reproducibly() {
        let game = opensacred_locate::original();
        let sound = read_game_file(&game.join("PAK/sound.pak")).unwrap();
        let pak = SoundPak::parse(&sound).unwrap();
        // The first PCM, the first IMA ADPCM and the first MP3 sample with leading zeros.
        let mut picked = Vec::new();
        for want in ["pcm", "adpcm", "mp3"] {
            let id = pak
                .ids()
                .find(|&id| match pak.get(id).unwrap().unwrap() {
                    Sample::Wav { format, .. } => {
                        (format.tag == 1 && want == "pcm")
                            || (format.tag == 0x11 && want == "adpcm")
                    }
                    Sample::Mp3 { lead, .. } => want == "mp3" && lead > 0,
                })
                .unwrap();
            picked.push(id);
        }
        let out = scratch_dir("sound");
        let summary = convert(&game, &out, &picked).unwrap();
        assert_eq!((summary.flac, summary.mp3, summary.profiles), (2, 1, 175));
        let dir = output_dir(&out);
        let pcm = |data: &[u8], format: &str| {
            let args = [
                "-f",
                format,
                "-i",
                "pipe:0",
                "-sample_fmt",
                "s16",
                "-f",
                "s16le",
                "pipe:1",
            ];
            ffmpeg::pipe(&args, data, "a test sample").unwrap()
        };
        let master = |slot: usize| {
            fs::read(dir.join(sample_file(u32::try_from(slot).unwrap(), MASTER_EXTENSION))).unwrap()
        };
        for &id in &picked[..2] {
            let Some(Sample::Wav { data, .. }) = pak.get(id).unwrap() else {
                panic!("{id}");
            };
            assert_eq!(pcm(&master(id), "flac"), pcm(data, "wav"), "sample {id}");
        }
        let flac = master(picked[2]);
        let Some(Sample::Mp3 { data, lead }) = pak.get(picked[2]).unwrap() else {
            panic!("{}", picked[2]);
        };
        assert_eq!(pcm(&flac, "flac"), pcm(&data[lead..], "mp3"));
        let first = master(picked[0]);
        convert(&game, &out, &picked[..1]).unwrap();
        assert_eq!(master(picked[0]), first);
        let index: Sound = ron::from_str(&fs::read_to_string(dir.join(INDEX)).unwrap()).unwrap();
        assert_eq!(index.samples, [u32::try_from(picked[0]).unwrap()]);
        assert_eq!(index.music.len(), 173);
        // docs/02 §10.3: 154 music files hold bytes before their first frame.
        assert_eq!(summary.music_trimmed, 154);
        // The first music file: the PCM of its FLAC, that of the MP3 from its first frame.
        let first = &index.music[0];
        let ours = fs::read(dir.join(first.file(MASTER_EXTENSION))).unwrap();
        let theirs = fs::read(game.join("mp3").join(format!("{}.mp3", first.name))).unwrap();
        let start = mp3_first_frame(&theirs).unwrap();
        assert_eq!(
            pcm(&ours, "flac"),
            pcm(&theirs[start..], "mp3"),
            "{}",
            first.name
        );
        assert!(
            index
                .music
                .iter()
                .all(|m| dir.join(m.file(MASTER_EXTENSION)).is_file())
        );
        assert_eq!(index.music.iter().filter(|m| m.id.is_some()).count(), 171);
        assert_eq!(index.names.len(), 6869);
        let wood = index.music.iter().find(|m| m.id == Some(6560)).unwrap();
        assert_eq!(wood.name, "MUSIC_WOOD01");
        let footsteps = index
            .profiles
            .iter()
            .find(|p| p.name == "footsteps_hero_male")
            .unwrap();
        assert_eq!(footsteps.groups[1], [1020, 1021, 1022]);
        assert_eq!(footsteps.groups[2], [1010]);
        fs::remove_dir_all(out).unwrap();
    }
}
