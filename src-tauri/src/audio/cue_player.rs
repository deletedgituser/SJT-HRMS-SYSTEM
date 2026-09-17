use std::{io::Cursor, path::Path, sync::{mpsc::{self, Sender}, Arc, Mutex}};

use cpal::traits::{DeviceTrait, HostTrait};
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink};
use rusqlite::params;
use uuid::Uuid;

use super::builtin_cues;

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
            let mut output: Option<(OutputStream, OutputStreamHandle)> = None;
            let mut output_name: Option<String> = None;
            let mut active_sink: Option<Sink> = None;
            while let Ok(CueCommand::Play { cue, sequence }) = receiver.recv() {
                if let Some(sink) = active_sink.take() { sink.stop(); }

                let current_device = cpal::default_host().default_output_device().and_then(|device| {
                    let name = device.name().ok()?;
                    Some((device, name))
                });
                let device_changed = current_device.as_ref().map(|(_, name)| output_name.as_deref() != Some(name.as_str())).unwrap_or(output_name.is_some());
                if device_changed || output.is_none() {
                    output = None;
                    output_name = None;
                    if let Some((device, name)) = current_device {
                        match OutputStream::try_from_device(&device) {
                            Ok((new_stream, new_handle)) => {
                                output = Some((new_stream, new_handle));
                                output_name = Some(name.clone());
                                debug_output_change(&name, device_changed);
                            }
                            Err(_) => debug_failure(&cue, sequence, "CUE_AUDIO_UNAVAILABLE"),
                        }
                    } else {
                        debug_failure(&cue, sequence, "CUE_AUDIO_UNAVAILABLE");
                    }
                }
                let Some((_, handle)) = output.as_ref() else {
                    debug_failure(&cue, sequence, "CUE_AUDIO_UNAVAILABLE");
                    continue;
                };
                let Ok(sink) = Sink::try_new(handle) else {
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
    let bytes = builtin_cues::get(builtin_name).ok_or("CUE_AUDIO_NOT_FOUND")?.bytes;
    let decoder = Decoder::new(Cursor::new(bytes)).map_err(|_| "CUE_AUDIO_DECODE_FAILED")?;
    sink.append(decoder);
    Ok(())
}

fn debug_failure(cue: &str, sequence: u64, category: &str) {
    if cfg!(debug_assertions) {
        eprintln!("[cue-debug] native playback failed cue={} sequence={} category={}", cue, sequence, category);
    }
}

fn debug_output_change(device_name: &str, changed: bool) {
    if cfg!(debug_assertions) {
        eprintln!("[cue-debug] output device={} device_changed={}", device_name, changed);
    }
}
