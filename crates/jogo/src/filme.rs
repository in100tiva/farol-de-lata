//! O filme do robô: as imagens vão cruas para o ffmpeg, e o som sai da mesa na mesma marcha, 1.600 amostras por quadro.
use som::mesa::Mesa;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

const QUADROS: f32 = 30.0;
const AMOSTRAS: usize = (som::base::TAXA / QUADROS) as usize;

pub struct Filme {
    ff: Child,
    mesa: Mesa,
    som: BufWriter<File>,
    /// Tempo de jogo desde o último quadro filmado, e quantos já foram.
    t: f32,
    feitos: u32,
    /// O arquivo pronto. Ao lado dele ficam, até o fim, a imagem sem som e o som sem imagem.
    arq: PathBuf,
}

fn ffmpeg() -> Command {
    let mut c = Command::new("ffmpeg");
    c.args(["-hide_banner", "-loglevel", "error", "-y"]);
    c
}

impl Filme {
    /// Precisa do ffmpeg no caminho do sistema.
    pub fn novo(arq: &str, w: u32, h: u32, mesa: Mesa) -> Result<Filme, String> {
        let arq = PathBuf::from(arq);
        if let Some(pasta) = arq.parent() {
            let _ = std::fs::create_dir_all(pasta);
        }
        let som = BufWriter::new(File::create(arq.with_extension("som")).map_err(|e| format!("{}: {e}", arq.display()))?);
        let entra = ["-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{w}x{h}"), "-r", "30", "-i", "-"];
        let ff = ffmpeg().args(entra).args(["-pix_fmt", "yuv420p", "-crf", "17"]).arg(arq.with_extension("mudo.mp4")).stdin(Stdio::piped()).spawn().map_err(|e| format!("ffmpeg: {e}"))?;
        Ok(Filme { ff, mesa, som, t: 0.0, feitos: 0, arq })
    }
    /// Passou `dt` de jogo: quantos quadros de filme cabem nele?
    pub fn vez(&mut self, dt: f32) -> u32 {
        self.t += dt;
        let n = (self.t * QUADROS + 0.01) as u32;
        self.t -= n as f32 / QUADROS;
        n
    }
    /// Segundos de filme até agora.
    pub fn agora(&self) -> f32 {
        self.feitos as f32 / QUADROS
    }
    pub fn quadro(&mut self, px: &[u8]) -> std::io::Result<()> {
        self.feitos += 1;
        for _ in 0..AMOSTRAS {
            for lado in self.mesa.proximo() {
                self.som.write_all(&lado.to_le_bytes())?;
            }
        }
        self.ff.stdin.as_mut().map_or(Ok(()), |s| s.write_all(px))
    }
    /// Junta imagem e som.
    pub fn fechar(mut self) -> Result<(), String> {
        let (mudo, som) = (self.arq.with_extension("mudo.mp4"), self.arq.with_extension("som"));
        self.som.flush().map_err(|e| format!("{}: {e}", som.display()))?;
        // Fechar a entrada avisa o ffmpeg que as imagens acabaram.
        drop(self.ff.stdin.take());
        let imagem = self.ff.wait().is_ok_and(|s| s.success());
        let junto = ffmpeg().arg("-i").arg(&mudo).args(["-f", "f32le", "-ar", "48000", "-ac", "2", "-i"]).arg(&som).args(["-c:v", "copy", "-c:a", "aac", "-b:a", "192k", "-shortest", "-movflags", "+faststart"]).arg(&self.arq).status();
        if !imagem || !junto.is_ok_and(|s| s.success()) {
            return Err(format!("o ffmpeg não terminou {}", self.arq.display()));
        }
        let _ = (std::fs::remove_file(mudo), std::fs::remove_file(som));
        Ok(())
    }
}
