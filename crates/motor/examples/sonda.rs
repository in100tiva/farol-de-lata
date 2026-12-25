//! Sonda: mostra as placas de vídeo e mede quanto cada tipo de trabalho custa neste PC.
//! Uso: cargo run --release -p motor --example sonda
use std::time::Instant;

const WGSL: &str = r#"
struct U { n: u32, lado: u32, a: f32, b: f32 }
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;

struct V { @builtin(position) p: vec4f, @location(0) uv: vec2f }
@vertex fn vs_tela(@builtin(vertex_index) i: u32) -> V {
  let uv = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return V(vec4f(uv * 2.0 - 1.0, 0.5, 1.0), uv);
}
@fragment fn fs_amostras(v: V) -> @location(0) vec4f {
  var c = vec4f(0.0);
  for (var i = 0u; i < u.n; i++) {
    let a = f32(i) * 2.4;
    c += textureSampleLevel(tex, smp, v.uv + vec2f(cos(a), sin(a)) * 0.01 * sqrt(f32(i)), 0.0);
  }
  return c / f32(max(u.n, 1u));
}
@fragment fn fs_conta(v: V) -> @location(0) vec4f {
  var c = v.uv.xyx;
  for (var i = 0u; i < u.n; i++) { c = normalize(c * 1.01 + vec3f(0.1, pow(abs(c.y), 1.7), 0.3)); }
  return vec4f(c, 1.0);
}
// Um "tufo" de 32 triângulos por instância, espalhado na tela.
@vertex fn vs_tri(@builtin(vertex_index) i: u32, @builtin(instance_index) k: u32) -> V {
  let t = f32(i / 3u); let c = i % 3u;
  let gx = f32(k % u.lado) / f32(u.lado); let gy = f32(k / u.lado) / f32(u.lado);
  let base = vec2f(gx, gy) * 2.0 - 1.0 + vec2f(fract(t * 0.618), fract(t * 0.382)) * 0.02;
  let o = array<vec2f,3>(vec2f(0.0,0.0), vec2f(0.004,0.0), vec2f(0.002,0.012));
  return V(vec4f(base + o[c], fract(t * 0.37 + gy), 1.0), base);
}
@fragment fn fs_tri(v: V) -> @location(0) vec4f { return vec4f(v.uv, v.p.z, 1.0); }
"#;

fn main() {
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
    desc.backends = wgpu::Backends::DX12 | wgpu::Backends::VULKAN;
    let inst = wgpu::Instance::new(desc);
    for ad in pollster::block_on(inst.enumerate_adapters(wgpu::Backends::all())) {
        let i = ad.get_info();
        println!("\n### {:?} | {} | {:?} | driver {} {}", i.backend, i.name, i.device_type, i.driver, i.driver_info);
        if i.device_type == wgpu::DeviceType::Cpu {
            continue;
        }
        let f = ad.features();
        for (n, b) in [
            ("TIMESTAMP_QUERY", wgpu::Features::TIMESTAMP_QUERY),
            ("TEXTURE_COMPRESSION_BC", wgpu::Features::TEXTURE_COMPRESSION_BC),
            ("RG11B10UFLOAT_RENDERABLE", wgpu::Features::RG11B10UFLOAT_RENDERABLE),
            ("FLOAT32_FILTERABLE", wgpu::Features::FLOAT32_FILTERABLE),
            ("SHADER_F16", wgpu::Features::SHADER_F16),
            ("INDIRECT_FIRST_INSTANCE", wgpu::Features::INDIRECT_FIRST_INSTANCE),
            ("MULTI_DRAW_INDIRECT_COUNT", wgpu::Features::MULTI_DRAW_INDIRECT_COUNT),
        ] {
            print!("{n}={} ", f.contains(b));
        }
        let l = ad.limits();
        println!("\n tex2d={} camadas={} storage/estagio={} binding={}MB", l.max_texture_dimension_2d, l.max_texture_array_layers, l.max_storage_buffers_per_shader_stage, l.max_storage_buffer_binding_size >> 20);
        medir(&ad);
    }
}

fn medir(ad: &wgpu::Adapter) {
    let t0 = Instant::now();
    let (dev, fila) = pollster::block_on(ad.request_device(&wgpu::DeviceDescriptor {
        required_features: wgpu::Features::TIMESTAMP_QUERY,
        required_limits: ad.limits(),
        ..Default::default()
    }))
    .expect("dispositivo");
    println!(" dispositivo em {:.0} ms", t0.elapsed().as_secs_f32() * 1000.0);
    let t0 = Instant::now();
    let sh = dev.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(WGSL.into()) });
    let fmt = wgpu::TextureFormat::Rgba16Float;
    let fazer = |vs: &str, fs: &str, prof: bool| {
        dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState { module: &sh, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: prof.then(|| wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: &sh, entry_point: Some(fs), compilation_options: Default::default(), targets: &[Some(fmt.into())] }),
            multiview_mask: None,
            cache: None,
        })
    };
    let p_am = fazer("vs_tela", "fs_amostras", false);
    let p_ct = fazer("vs_tela", "fs_conta", false);
    let p_tri = fazer("vs_tri", "fs_tri", true);
    println!(" 3 pipelines em {:.0} ms", t0.elapsed().as_secs_f32() * 1000.0);

    let tex = |w: u32, h: u32, f: wgpu::TextureFormat| {
        dev.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: f,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
    };
    let origem = tex(1920, 1080, fmt);
    let smp = dev.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, ..Default::default() });
    let qs = dev.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: 2 });
    let rb = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    let ler = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    let ub = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });

    let rodar = |nome: &str, pipe: &wgpu::RenderPipeline, usa: (bool, bool), w: u32, h: u32, n: u32, verts: u32, insts: u32, prof: bool| {
        let alvo = tex(w, h, fmt);
        let z = tex(w, h, wgpu::TextureFormat::Depth32Float);
        let lado = (insts as f32).sqrt().ceil() as u32;
        fila.write_buffer(&ub, 0, bytemuck::cast_slice(&[n, lado, 0, 0]));
        let mut ent = vec![];
        if usa.0 {
            ent.push(wgpu::BindGroupEntry { binding: 0, resource: ub.as_entire_binding() });
        }
        if usa.1 {
            ent.push(wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&origem) });
            ent.push(wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&smp) });
        }
        let bg = dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pipe.get_bind_group_layout(0), entries: &ent });
        let mut tempos = vec![];
        for _ in 0..24 {
            let mut e = dev.create_command_encoder(&Default::default());
            {
                let mut rp = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: None,
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &alvo, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store } })],
                    depth_stencil_attachment: prof.then_some(wgpu::RenderPassDepthStencilAttachment { view: &z, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
                    timestamp_writes: Some(wgpu::RenderPassTimestampWrites { query_set: &qs, beginning_of_pass_write_index: Some(0), end_of_pass_write_index: Some(1) }),
                    ..Default::default()
                });
                rp.set_pipeline(pipe);
                rp.set_bind_group(0, &bg, &[]);
                rp.draw(0..verts, 0..insts);
            }
            e.resolve_query_set(&qs, 0..2, &rb, 0);
            e.copy_buffer_to_buffer(&rb, 0, &ler, 0, 16);
            fila.submit([e.finish()]);
            ler.slice(..).map_async(wgpu::MapMode::Read, |_| {});
            dev.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            {
                let d = ler.slice(..).get_mapped_range().expect("mapa");
                let t: Vec<u64> = d.as_chunks::<8>().0.iter().map(|c| u64::from_le_bytes(*c)).collect();
                tempos.push((t[1].wrapping_sub(t[0])) as f32 * fila.get_timestamp_period() / 1e6);
            }
            ler.unmap();
        }
        tempos.sort_by(f32::total_cmp);
        println!(" {nome:<46} {:>7.2} ms (mediana)", tempos[tempos.len() / 2]);
    };
    rodar("tela 1080p, 1 amostra", &p_am, (true, true), 1920, 1080, 1, 3, 1, false);
    rodar("tela 1080p, 16 amostras", &p_am, (true, true), 1920, 1080, 16, 3, 1, false);
    rodar("tela 960x540, 32 amostras", &p_am, (true, true), 960, 540, 32, 3, 1, false);
    rodar("tela 1080p, conta x32", &p_ct, (true, false), 1920, 1080, 32, 3, 1, false);
    rodar("tela 1344x756, conta x32", &p_ct, (true, false), 1344, 756, 32, 3, 1, false);
    rodar("1M triangulos pequenos (32k tufos)", &p_tri, (true, false), 1920, 1080, 0, 96, 31250, true);
    rodar("3M triangulos pequenos (94k tufos)", &p_tri, (true, false), 1920, 1080, 0, 96, 93750, true);
}
