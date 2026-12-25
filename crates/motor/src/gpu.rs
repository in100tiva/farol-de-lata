//! Conversa com a placa de vídeo: abre o dispositivo e encurta a criação de recursos.
use wgpu::util::DeviceExt;

#[derive(Clone)]
pub struct Gpu {
    pub instancia: wgpu::Instance,
    pub placa: wgpu::Adapter,
    pub dev: wgpu::Device,
    pub fila: wgpu::Queue,
}

impl Gpu {
    /// Abre a melhor placa. Vulkan primeiro (mediu melhor no vídeo integrado), DX12 de reserva.
    /// `superficie` cria a janela de desenho a partir da instância.
    pub fn abrir<'a>(superficie: impl Fn(&wgpu::Instance) -> Option<wgpu::Surface<'a>>) -> Result<(Gpu, Option<wgpu::Surface<'a>>), String> {
        // Placa simulada pelo processador é lenta demais para jogar, mas basta para conferir o jogo num servidor sem vídeo.
        let simulada = std::env::var_os("ACEITA_PLACA_SIMULADA").is_some();
        let mut erros = String::new();
        for b in [wgpu::Backends::VULKAN, wgpu::Backends::DX12] {
            let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
            d.backends = b;
            let instancia = wgpu::Instance::new(d);
            let sup = superficie(&instancia);
            let pedido = wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: sup.as_ref(), ..Default::default() };
            let placa = match pollster::block_on(instancia.request_adapter(&pedido)) {
                Ok(p) if simulada || p.get_info().device_type != wgpu::DeviceType::Cpu => p,
                Ok(_) => continue,
                Err(e) => {
                    erros += &format!("{b:?}: {e}. ");
                    continue;
                }
            };
            let quero = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::RG11B10UFLOAT_RENDERABLE;
            let limites = wgpu::Limits { max_texture_array_layers: 256, max_buffer_size: placa.limits().max_buffer_size, ..Default::default() }.using_resolution(placa.limits());
            // Blocos pequenos: os grandes deixavam mais de 100 MB reservados e vazios.
            let memoria = wgpu::MemoryHints::Manual { suballocated_device_memory_block_size: 8 << 20..16 << 20 };
            let pedido = wgpu::DeviceDescriptor { required_features: placa.features() & quero, required_limits: limites, memory_hints: memoria, ..Default::default() };
            match pollster::block_on(placa.request_device(&pedido)) {
                Ok((dev, fila)) => return Ok((Gpu { instancia, placa, dev, fila }, sup)),
                Err(e) => erros += &format!("{b:?}: {e}. "),
            }
        }
        Err(format!("nenhuma placa de vídeo com Vulkan ou DirectX 12 respondeu. {erros}"))
    }

    /// Para foto, robô e vitrine: sem janela, um programa por vez no computador e em prioridade baixa.
    pub fn sem_janela() -> Result<Gpu, String> {
        crate::vez::ceder();
        crate::vez::esperar_a_vez();
        Ok(Gpu::abrir(|_| None)?.0)
    }

    /// Placa de vídeo própria, e não a que divide a memória com o processador.
    pub fn dedicada(&self) -> bool {
        self.placa.get_info().device_type == wgpu::DeviceType::DiscreteGpu
    }
    pub fn nome(&self) -> String {
        let i = self.placa.get_info();
        format!("{} ({:?})", i.name, i.backend)
    }

    /// Entrega já o que está na fila e espera chegar: a cópia de viagem de cada envio volta para o sistema.
    /// Sem isto, abrir o jogo guardaria tudo em dobro na memória.
    pub fn escoar(&self) {
        self.fila.submit([]);
        let _ = self.dev.poll(wgpu::PollType::wait_indefinitely());
    }

    pub fn buffer(&self, nome: &str, tam: u64, uso: wgpu::BufferUsages) -> wgpu::Buffer {
        self.dev.create_buffer(&wgpu::BufferDescriptor { label: Some(nome), size: tam.max(16).next_multiple_of(16), usage: uso | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
    }

    pub fn buffer_com(&self, nome: &str, dados: &[u8], uso: wgpu::BufferUsages) -> wgpu::Buffer {
        self.dev.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some(nome), contents: dados, usage: uso | wgpu::BufferUsages::COPY_DST })
    }

    /// Textura que serve de alvo de desenho e de leitura.
    pub fn alvo(&self, nome: &str, w: u32, h: u32, f: wgpu::TextureFormat) -> Alvo {
        let tex = self.dev.create_texture(&wgpu::TextureDescriptor {
            label: Some(nome),
            size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: f,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let v = tex.create_view(&Default::default());
        Alvo { tex, v, w: w.max(1), h: h.max(1) }
    }

    /// Lista de texturas do mesmo tamanho. `camadas[c][m]` = bytes da camada c no nível m.
    pub fn textura_lista(&self, nome: &str, t: u32, f: wgpu::TextureFormat, camadas: &[Vec<Vec<u8>>]) -> wgpu::TextureView {
        let mips = camadas[0].len() as u32;
        let tex = self.dev.create_texture(&wgpu::TextureDescriptor {
            label: Some(nome),
            size: wgpu::Extent3d { width: t, height: t, depth_or_array_layers: camadas.len() as u32 },
            mip_level_count: mips,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: f,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let bpp = f.block_copy_size(None).unwrap_or(4);
        for (c, niveis) in camadas.iter().enumerate() {
            for (m, dados) in niveis.iter().enumerate() {
                let l = (t >> m).max(1);
                self.fila.write_texture(
                    wgpu::TexelCopyTextureInfo { texture: &tex, mip_level: m as u32, origin: wgpu::Origin3d { x: 0, y: 0, z: c as u32 }, aspect: wgpu::TextureAspect::All },
                    dados,
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(l * bpp), rows_per_image: Some(l) },
                    wgpu::Extent3d { width: l, height: l, depth_or_array_layers: 1 },
                );
            }
            if c % 4 == 3 {
                self.escoar();
            }
        }
        tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
    }

    /// Sem `dados` ela nasce zerada, que é como a placa entrega textura nova.
    pub fn textura(&self, nome: &str, w: u32, h: u32, f: wgpu::TextureFormat, dados: &[u8]) -> Alvo {
        let a = self.so_leitura(nome, w, h, f, 1);
        if !dados.is_empty() {
            self.escrever(&a, dados);
        }
        a
    }
    /// Textura quadrada com os níveis menores já calculados. Nível vazio nasce zerado.
    pub fn textura_mips(&self, nome: &str, lado: u32, f: wgpu::TextureFormat, niveis: &[Vec<u8>]) -> Alvo {
        let a = self.so_leitura(nome, lado, lado, f, niveis.len() as u32);
        let bpp = f.block_copy_size(None).unwrap_or(4);
        for (m, d) in niveis.iter().enumerate().filter(|x| !x.1.is_empty()) {
            let l = (lado >> m).max(1);
            self.fila.write_texture(
                wgpu::TexelCopyTextureInfo { mip_level: m as u32, ..a.tex.as_image_copy() },
                d,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(l * bpp), rows_per_image: Some(l) },
                wgpu::Extent3d { width: l, height: l, depth_or_array_layers: 1 },
            );
        }
        a
    }
    fn so_leitura(&self, nome: &str, w: u32, h: u32, f: wgpu::TextureFormat, mips: u32) -> Alvo {
        let tex = self.dev.create_texture(&wgpu::TextureDescriptor {
            label: Some(nome),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: mips,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: f,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let v = tex.create_view(&Default::default());
        Alvo { tex, v, w, h }
    }
    pub fn escrever(&self, a: &Alvo, dados: &[u8]) {
        let bpp = a.tex.format().block_copy_size(None).unwrap_or(4);
        self.fila.write_texture(a.tex.as_image_copy(), dados, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(a.w * bpp), rows_per_image: Some(a.h) }, a.tex.size());
    }

    pub fn amostrador(&self, repete: bool, linear: bool, aniso: u16) -> wgpu::Sampler {
        // A placa simulada antiga (Mesa 23) leva segundos por foto com este filtro.
        let aniso = if self.placa.get_info().device_type == wgpu::DeviceType::Cpu { 1 } else { aniso };
        let f = if linear { wgpu::FilterMode::Linear } else { wgpu::FilterMode::Nearest };
        let e = if repete { wgpu::AddressMode::Repeat } else { wgpu::AddressMode::ClampToEdge };
        self.dev.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: e,
            address_mode_v: e,
            address_mode_w: e,
            mag_filter: f,
            min_filter: f,
            mipmap_filter: if linear { wgpu::MipmapFilterMode::Linear } else { wgpu::MipmapFilterMode::Nearest },
            anisotropy_clamp: aniso,
            ..Default::default()
        })
    }

    /// Compila um shader juntando a parte comum. Em desenvolvimento lê o arquivo do disco, então
    /// ajustar luz e cor não exige recompilar o Rust.
    pub fn shader(&self, nome: &str, comum: &str, corpo: &str) -> wgpu::ShaderModule {
        let fonte = if comum.is_empty() { texto(nome, corpo) } else { texto("comum", comum) + "\n" + &texto(nome, corpo) };
        self.dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(nome), source: wgpu::ShaderSource::Wgsl(fonte.into()) })
    }

    pub fn grupo(&self, layout: &wgpu::BindGroupLayout, itens: &[wgpu::BindingResource]) -> wgpu::BindGroup {
        let e: Vec<_> = itens.iter().enumerate().map(|(k, r)| wgpu::BindGroupEntry { binding: k as u32, resource: r.clone() }).collect();
        self.dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &e })
    }

    pub fn layout(&self, tipos: &[(wgpu::ShaderStages, wgpu::BindingType)]) -> wgpu::BindGroupLayout {
        let e: Vec<_> = tipos.iter().enumerate().map(|(k, (v, t))| wgpu::BindGroupLayoutEntry { binding: k as u32, visibility: *v, ty: *t, count: None }).collect();
        self.dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &e })
    }

    pub fn pipeline_layout(&self, grupos: &[&wgpu::BindGroupLayout]) -> wgpu::PipelineLayout {
        let g: Vec<_> = grupos.iter().map(|g| Some(*g)).collect();
        self.dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &g, immediate_size: 0 })
    }

    /// Passe de tela cheia: um triângulo e o fragmento `fs`.
    pub fn tela_cheia(&self, layout: &wgpu::PipelineLayout, sh: &wgpu::ShaderModule, fs: &str, f: wgpu::TextureFormat, blend: Option<wgpu::BlendState>) -> wgpu::RenderPipeline {
        self.dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(fs),
            layout: Some(layout),
            vertex: wgpu::VertexState { module: sh, entry_point: Some("vs_tela"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: sh, entry_point: Some(fs), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format: f, blend, write_mask: wgpu::ColorWrites::ALL })] }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// Lê uma textura RGBA8/BGRA8 de volta para a memória, em RGBA.
    pub fn ler_pixels(&self, a: &Alvo) -> Vec<u8> {
        let linha = (a.w * 4).next_multiple_of(256);
        let b = self.dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: (linha * a.h) as u64, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut e = self.dev.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(a.tex.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &b, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(linha), rows_per_image: None } }, a.tex.size());
        self.fila.submit([e.finish()]);
        b.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        self.dev.poll(wgpu::PollType::wait_indefinitely()).ok();
        let d = b.slice(..).get_mapped_range().expect("leitura da imagem");
        let mut s = Vec::with_capacity((a.w * a.h * 4) as usize);
        for y in 0..a.h {
            let i = (y * linha) as usize;
            s.extend_from_slice(&d[i..i + a.w as usize * 4]);
        }
        if matches!(a.tex.format(), wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb) {
            s.as_chunks_mut::<4>().0.iter_mut().for_each(|p| p.swap(0, 2));
        }
        s
    }
}

/// Texto de um shader: o do disco em desenvolvimento, o embutido no jogo pronto.
pub(crate) fn texto(arq: &str, embutido: &str) -> String {
    if cfg!(debug_assertions)
        && let Ok(t) = std::fs::read_to_string(format!("{}/src/shaders/{arq}.wgsl", env!("CARGO_MANIFEST_DIR")))
    {
        return t;
    }
    embutido.to_string()
}

pub struct Alvo {
    pub tex: wgpu::Texture,
    pub v: wgpu::TextureView,
    pub w: u32,
    pub h: u32,
}

/// Grava um PNG RGBA.
pub fn salvar_png(caminho: &std::path::Path, w: u32, h: u32, rgba: &[u8]) -> std::io::Result<()> {
    if let Some(p) = caminho.parent() {
        std::fs::create_dir_all(p)?;
    }
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(caminho)?), w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut wr = e.write_header().map_err(std::io::Error::other)?;
    wr.write_image_data(rgba).map_err(std::io::Error::other)
}
