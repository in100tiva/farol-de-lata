//! O aparelho de som. Um fio só dele abre a saída padrão do sistema e abre de novo se ela sumir ou mudar.
use crate::mesa::Mesa;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, Error, ErrorKind, FromSample, I24, SampleFormat, SizedSample, Stream, StreamConfig};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub enum Recado {
    Caiu,
    Fim,
}

/// Liga a mesa na saída padrão. Se ainda não há aparelho de som, espera aparecer um: fone ligado no meio da
/// partida também toca. Mande `Recado::Fim` para desligar.
pub fn abrir(mesa: Mesa) -> Option<Sender<Recado>> {
    let (avisos, escuta) = channel();
    let a = avisos.clone();
    std::thread::Builder::new().name("som".into()).spawn(move || vigiar(mesa, a, escuta)).ok()?;
    Some(avisos)
}

fn vigiar(mesa: Mesa, avisos: Sender<Recado>, escuta: Receiver<Recado>) {
    let guarda = Arc::new(Mutex::new(Some(mesa)));
    loop {
        let fluxo = cpal::default_host().default_output_device().and_then(|a| ligar(&a, &guarda, &avisos).ok());
        // Sem aparelho, tenta de novo de tempos em tempos.
        let aviso = if fluxo.is_some() { escuta.recv().map_err(|_| RecvTimeoutError::Disconnected) } else { escuta.recv_timeout(Duration::from_secs(2)) };
        drop(fluxo);
        if matches!(aviso, Ok(Recado::Fim) | Err(RecvTimeoutError::Disconnected)) {
            return;
        }
        // Um tombo só costuma avisar várias vezes, e o sistema leva um instante para eleger outro aparelho.
        std::thread::sleep(Duration::from_millis(300));
        while let Ok(a) = escuta.try_recv() {
            if matches!(a, Recado::Fim) {
                return;
            }
        }
    }
}

/// A mesa emprestada ao fio de áudio: quando o fluxo fecha, ela volta sozinha para a guarda.
struct Emprestada {
    mesa: Option<Mesa>,
    guarda: Arc<Mutex<Option<Mesa>>>,
}

impl Drop for Emprestada {
    fn drop(&mut self) {
        *self.guarda.lock().unwrap_or_else(|e| e.into_inner()) = self.mesa.take();
    }
}

fn ligar(aparelho: &Device, guarda: &Arc<Mutex<Option<Mesa>>>, avisos: &Sender<Recado>) -> Result<Stream, Error> {
    let jeito = aparelho.default_output_config()?;
    let mut mesa = guarda.lock().unwrap_or_else(|e| e.into_inner()).take().ok_or(ErrorKind::DeviceBusy)?;
    mesa.recomecar(jeito.sample_rate() as f32);
    let (config, mesa) = (jeito.config(), Emprestada { mesa: Some(mesa), guarda: guarda.clone() });
    let fluxo = match jeito.sample_format() {
        SampleFormat::F32 => montar::<f32>(aparelho, config, mesa, avisos),
        SampleFormat::I16 => montar::<i16>(aparelho, config, mesa, avisos),
        SampleFormat::I24 => montar::<I24>(aparelho, config, mesa, avisos),
        SampleFormat::I32 => montar::<i32>(aparelho, config, mesa, avisos),
        SampleFormat::U16 => montar::<u16>(aparelho, config, mesa, avisos),
        SampleFormat::U8 => montar::<u8>(aparelho, config, mesa, avisos),
        SampleFormat::F64 => montar::<f64>(aparelho, config, mesa, avisos),
        _ => Err(ErrorKind::UnsupportedConfig.into()),
    }?;
    fluxo.play()?;
    Ok(fluxo)
}

fn montar<T: SizedSample + FromSample<f32>>(aparelho: &Device, config: StreamConfig, mut mesa: Emprestada, avisos: &Sender<Recado>) -> Result<Stream, Error> {
    let (canais, avisos) = (config.channels as usize, avisos.clone());
    let mut primeira = true;
    aparelho.build_output_stream(
        config,
        move |saida: &mut [T], _: &cpal::OutputCallbackInfo| {
            // Este fio tem poucos milissegundos por pedaço: com o processador cheio, passa na frente do resto.
            if std::mem::take(&mut primeira) {
                crate::banco::prioridade(15);
            }
            if let Some(m) = &mut mesa.mesa {
                m.encher(saida, canais);
            }
        },
        // Engasgo e falta de prioridade passam sozinhos; o resto pede para abrir de novo.
        move |e: Error| {
            if !matches!(e.kind(), ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged) {
                let _ = avisos.send(Recado::Caiu);
            }
        },
        None,
    )
}
