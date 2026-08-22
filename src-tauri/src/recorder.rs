use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

#[derive(Default)]
pub struct Recorder(Mutex<Option<(Sender<()>, JoinHandle<Result<String, String>>)>>);

impl Recorder {
    pub fn start(&self, path: PathBuf) -> Result<(), String> {
        let mut slot = self.0.lock().unwrap();
        if slot.is_some() {
            return Err("enregistrement déjà en cours".into());
        }
        let (stop, rx) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let thread = std::thread::spawn(move || capture(path, rx, ready));
        match started.recv() {
            Ok(Ok(())) => {
                *slot = Some((stop, thread));
                Ok(())
            }
            Ok(Err(e)) => Err(e),
            Err(_) => Err("le thread d'enregistrement s'est arrêté".into()),
        }
    }

    pub fn stop(&self) -> Result<String, String> {
        let (stop, thread) = self.0.lock().unwrap().take().ok_or("aucun enregistrement")?;
        let _ = stop.send(());
        thread.join().map_err(|_| "thread d'enregistrement interrompu".to_string())?
    }
}
fn capture(
    path: PathBuf,
    stop: Receiver<()>,
    ready: Sender<Result<(), String>>,
) -> Result<String, String> {
    let open = || -> Result<(cpal::Stream, Arc<Mutex<Vec<f32>>>, u32), String> {
        let device = cpal::default_host()
            .default_input_device()
            .ok_or("aucun micro disponible")?;
        let config = device.default_input_config().map_err(|e| e.to_string())?;
        if config.sample_format() != cpal::SampleFormat::F32 {
            return Err(format!("format non géré : {}", config.sample_format()));
        }

        let rate = config.sample_rate();
        let channels = config.channels() as usize;
        let samples = Arc::new(Mutex::new(Vec::<f32>::new()));
        let sink = samples.clone();

        let stream = device
            .build_input_stream(
                config.into(),
                move |data: &[f32], _: &_| {
                    let mono = data.chunks(channels).map(|f| f.iter().sum::<f32>() / f.len() as f32);
                    sink.lock().unwrap().extend(mono);
                },
                |e| eprintln!("[ora] flux audio : {e}"),
                None,
            )
            .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok((stream, samples, rate))
    };

    let (stream, samples, rate) = match open() {
        Ok(v) => {
            let _ = ready.send(Ok(()));
            v
        }
        Err(e) => {
            let _ = ready.send(Err(e.clone()));
            return Err(e);
        }
    };

    let _ = stop.recv();
    drop(stream);

    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::create(&path, spec).map_err(|e| e.to_string())?;
    for s in samples.lock().unwrap().iter() {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        wav.write_sample(v).map_err(|e| e.to_string())?;
    }
    wav.finalize().map_err(|e| e.to_string())?;

    Ok(path.to_string_lossy().into_owned())
}