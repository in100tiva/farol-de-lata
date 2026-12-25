# Faz o <fonte>.pares de cada .ttf desta pasta: n vezes (u16 a, u16 b, i16 milésimos de em).
# Uso: uv run --no-project --with uharfbuzz python gerar_pares.py .
import pathlib, struct, sys, unicodedata
import uharfbuzz as hb

letras = [chr(c) for c in range(32, 127)] + list('áàâãéêíóôõúüçÁÀÂÃÉÊÍÓÔÕÚÜÇ“”‘’–—…•×°ªº½')
for arq in sorted(pathlib.Path(sys.argv[1]).glob('*.ttf')):
    face = hb.Face(hb.Blob.from_file_path(str(arq)))
    fonte, em = hb.Font(face), face.upem

    def larg(t, kern):
        b = hb.Buffer()
        b.add_str(t)
        b.guess_segment_properties()
        hb.shape(fonte, b, {'kern': kern, 'liga': False, 'calt': False, 'clig': False})
        return sum(g.x_advance for g in b.glyph_positions)

    par = {(a, c): larg(a + c, True) - larg(a + c, False) for a in letras for c in letras}
    nua = lambda c: unicodedata.normalize('NFD', c)[0]
    pares = []
    for (a, c), k in par.items():
        # Há fonte que só ajusta letra sem acento. "Vó" leva metade do ajuste de "Vo": o acento pede folga.
        if not k and nua(a) + nua(c) != a + c:
            k = par[nua(a), nua(c)] / 2
        if round(k * 1000 / em):
            pares.append((ord(a), ord(c), round(k * 1000 / em)))
    arq.with_suffix('.pares').write_bytes(b''.join(struct.pack('<HHh', *p) for p in pares))
    print(arq.stem, len(pares), 'pares')