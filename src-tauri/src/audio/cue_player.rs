use std::{io::Cursor, path::Path, sync::{mpsc::{self, Sender}, Arc, Mutex}};

use rodio::{Decoder, OutputStream, Sink};
use rusqlite::params;
use uuid::Uuid;

enum CueCommand {
    Play { cue: String, sequence: u64 },
}

/// Thread-safe handle used by SessionEngine. The platform audio stream never
/// crosses this boundary; it is owned entirely by the dedicated audio thread.
pub struct CueAudioPlayer {
    sender: Sender<CueCommand>,
}

impl CueAudioPlayer {
    pub fn new(connection: Arc<Mutex<rusqlite::Connection>>, media_root: std::path::PathBuf) -> Arc<Self> {
        let (sender, receiver) = mpsc::channel::<CueCommand>();
        std::thread::spawn(move || {
            let output = OutputStream::try_default();
            let Ok((_stream, handle)) = output else {
                if cfg!(debug_assertions) { eprintln!("[cue-debug] native playback unavailable category=CUE_AUDIO_UNAVAILABLE"); }
                return;
            };
            let mut active_sink: Option<Sink> = None;
            while let Ok(CueCommand::Play { cue, sequence }) = receiver.recv() {
                if let Some(sink) = active_sink.take() { sink.stop(); }
                let Ok(sink) = Sink::try_new(&handle) else {
                    debug_failure(&cue, sequence, "CUE_AUDIO_UNAVAILABLE");
                    continue;
                };
                match append_cue(&sink, &cue, &connection, &media_root) {
                    Ok(()) => active_sink = Some(sink),
                    Err(category) => debug_failure(&cue, sequence, category),
                }
            }
        });
        Arc::new(Self { sender })
    }

    pub fn play_async(&self, cue: &str, sequence: u64) {
        let _ = self.sender.send(CueCommand::Play { cue: cue.to_owned(), sequence });
    }
}

fn append_cue(
    sink: &Sink,
    cue: &str,
    connection: &Arc<Mutex<rusqlite::Connection>>,
    media_root: &Path,
) -> Result<(), &'static str> {
    if let Some(name) = cue.strip_prefix("CUSTOM:") {
        let id = Uuid::parse_str(name).map_err(|_| "CUE_AUDIO_NOT_FOUND")?;
        let connection = connection.lock().map_err(|_| "CUE_AUDIO_UNAVAILABLE")?;
        let (relative_path, file_size_bytes): (String, i64) = connection.query_row(
            "SELECT relative_path,file_size_bytes FROM cue_audio WHERE id=?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).map_err(|_| "CUE_AUDIO_NOT_FOUND")?;
        let path = crate::media::validation::ensure_inside(media_root, &media_root.join(relative_path))
            .map_err(|_| "CUE_AUDIO_NOT_FOUND")?;
        let metadata = std::fs::metadata(&path).map_err(|_| "CUE_AUDIO_NOT_FOUND")?;
        if !metadata.is_file() || metadata.len() != file_size_bytes as u64 { return Err("CUE_AUDIO_NOT_FOUND"); }
        let file = std::fs::File::open(path).map_err(|_| "CUE_AUDIO_NOT_FOUND")?;
        let decoder = Decoder::new(std::io::BufReader::new(file)).map_err(|_| "CUE_AUDIO_DECODE_FAILED")?;
        sink.append(decoder);
        return Ok(());
    }

    let builtin_name = cue.strip_prefix("BUILTIN:").unwrap_or(cue);
    let bytes = builtin_wav(builtin_name).ok_or("CUE_AUDIO_NOT_FOUND")?;
    let decoder = Decoder::new(Cursor::new(bytes)).map_err(|_| "CUE_AUDIO_DECODE_FAILED")?;
    sink.append(decoder);
    Ok(())
}

fn debug_failure(cue: &str, sequence: u64, category: &str) {
    if cfg!(debug_assertions) {
        eprintln!("[cue-debug] native playback failed cue={} sequence={} category={}", cue, sequence, category);
    }
}

fn builtin_wav(cue: &str) -> Option<Vec<u8>> {
    let frequency = match cue {
        "PING" | "REMINDER_TWO_MINUTES" => 520.0,
        "DEFAULT_BUZZ" | "REMINDER_THREE_MINUTES" => 660.0,
        "INTERVAL_COMPLETE" | "REMINDER_FOUR_MINUTES" => 880.0,
        "REMINDER_FIVE_MINUTES" => 740.0,
        _ => return None,
    };
    let sample_rate = 44_100u32;
    let samples = (sample_rate as f32 * 0.24) as usize;
    let mut data = Vec::with_capacity(samples * 2);
    for index in 0..samples {
        let envelope = 1.0 - (index as f32 / samples as f32);
        let value = (2.0 * std::f32::consts::PI * frequency * index as f32 / sample_rate as f32).sin() * envelope * 0.35;
        data.extend_from_slice(&((value * i16::MAX as f32) as i16).to_le_bytes());
    }
    let mut wav = Vec::with_capacity(44 + data.len());
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data.len() as u32).to_le_bytes());
    wav.extend_from_slice(&data);
    Some(wav)
}
