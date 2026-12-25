//! Cronômetro da placa de vídeo: quanto cada passe do quadro custou, em milissegundos.
use crate::gpu::Gpu;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const MAX: u32 = 64;

pub struct Relogio {
    consulta: Option<(wgpu::QuerySet, wgpu::Buffer, wgpu::Buffer)>,
    passo_ns: f32,
    /// Nome de cada par começo-fim deste quadro.
    nomes: Mutex<Vec<&'static str>>,
    ocupado: Arc<AtomicBool>,
    pronto: Arc<AtomicBool>,
    pedidos: Vec<&'static str>,
    /// Última medição: (passe, ms). Passes com o mesmo nome são somados.
    pub ms: Vec<(&'static str, f32)>,
}

impl Relogio {
    pub fn novo(g: &Gpu) -> Self {
        let consulta = g.dev.features().contains(wgpu::Features::TIMESTAMP_QUERY).then(|| {
            let tam = MAX as u64 * 8;
            (
                g.dev.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: MAX }),
                g.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: tam, usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false }),
                g.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: tam, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false }),
            )
        });
        Relogio { consulta, passo_ns: g.fila.get_timestamp_period(), nomes: Default::default(), ocupado: Default::default(), pronto: Default::default(), pedidos: vec![], ms: vec![] }
    }

    pub(crate) fn comecar(&mut self) {
        self.nomes.lock().unwrap().clear();
    }

    pub(crate) fn marca(&self, nome: &'static str) -> Option<wgpu::RenderPassTimestampWrites<'_>> {
        let (q, _, _) = self.consulta.as_ref()?;
        let mut n = self.nomes.lock().unwrap();
        let k = n.len() as u32 * 2;
        if self.ocupado.load(Ordering::Acquire) || k + 2 > MAX {
            return None;
        }
        n.push(nome);
        Some(wgpu::RenderPassTimestampWrites { query_set: q, beginning_of_pass_write_index: Some(k), end_of_pass_write_index: Some(k + 1) })
    }

    pub(crate) fn fechar(&self, e: &mut wgpu::CommandEncoder) {
        let n = self.nomes.lock().unwrap().len() as u32 * 2;
        if let (Some((q, r, m)), true) = (&self.consulta, n > 0) {
            e.resolve_query_set(q, 0..n, r, 0);
            e.copy_buffer_to_buffer(r, 0, m, 0, n as u64 * 8);
        }
    }

    /// Depois do envio: pede a leitura e recolhe a anterior se já chegou. Nunca espera a placa. Quem entrega a leitura é o
    /// envio seguinte; chamar `poll` aqui fecharia o jogo, sem gravar, se a placa caísse no meio do quadro.
    pub(crate) fn pedir(&mut self) {
        let Some((_, _, m)) = &self.consulta else { return };
        let nomes = std::mem::take(&mut *self.nomes.lock().unwrap());
        if !nomes.is_empty() {
            self.pedidos = nomes;
            self.ocupado.store(true, Ordering::Release);
            let p = self.pronto.clone();
            m.slice(..).map_async(wgpu::MapMode::Read, move |r| p.store(r.is_ok(), Ordering::Release));
        }
        if self.pronto.swap(false, Ordering::AcqRel) {
            if let Ok(d) = m.slice(..).get_mapped_range() {
                let t: &[u64] = bytemuck::cast_slice(&d);
                self.ms.clear();
                for (k, nome) in self.pedidos.iter().enumerate() {
                    let v = t[k * 2 + 1].saturating_sub(t[k * 2]) as f32 * self.passo_ns / 1e6;
                    match self.ms.iter_mut().find(|x| x.0 == *nome) {
                        Some(x) => x.1 += v,
                        None => self.ms.push((nome, v)),
                    }
                }
            }
            m.unmap();
            self.ocupado.store(false, Ordering::Release);
        }
    }

    pub fn total(&self) -> f32 {
        self.ms.iter().map(|x| x.1).sum()
    }
}
