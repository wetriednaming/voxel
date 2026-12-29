// Compressão de chunks 32³ não uniformes do mundo sintético, em três formatos de entrada.
import zlib from 'node:zlib'; import fs from 'node:fs'; import { performance } from 'node:perf_hooks';
const dir = process.argv[2], c = zlib.constants; console.log(`# node ${process.version} zstd ${process.versions.zstd} zlib ${process.versions.zlib}; 1 thread; amostra de 1 em 3 chunks`);
const codecs = [['deflate-1', b => zlib.deflateRawSync(b, { level: 1 }), b => zlib.inflateRawSync(b)], ['deflate-6', b => zlib.deflateRawSync(b, { level: 6 }), b => zlib.inflateRawSync(b)],
  ...[1, 3, 9, 19].map(n => [`zstd-${n}`, b => zlib.zstdCompressSync(b, { params: { [c.ZSTD_c_compressionLevel]: n } }), b => zlib.zstdDecompressSync(b)])];
console.log('entrada;codec;bytes_por_chunk_bruto;bytes_por_chunk_comprimido;bytes_por_bloco;us_comprimir_mediana;us_descomprimir_mediana');
const med = a => a.sort((x, y) => x - y)[a.length >> 1];
for (const nome of ['denso', 'indice8', 'paleta']) {
  const f = fs.readFileSync(`${dir}/${nome}.bin`), l = []; for (let i = 0, k = 0; i < f.length; k++) { const n = f.readUInt32LE(i); if (k % 3 === 0) l.push(f.subarray(i + 4, i + 4 + n)); i += 4 + n; }
  const bruto = l.reduce((a, b) => a + b.length, 0) / l.length;
  for (const [cn, co, de] of codecs) { for (let i = 0; i < 30; i++) de(co(l[i % l.length])); const tc = [], td = []; let s = 0;
    for (const b of l) { let t = performance.now(); const z = co(b); tc.push(performance.now() - t); s += z.length; t = performance.now(); const o = de(z); td.push(performance.now() - t); if (!o.equals(b)) throw new Error('ida e volta falhou'); }
    console.log([nome, cn, bruto.toFixed(0), (s / l.length).toFixed(0), (s / l.length / 32768).toFixed(4), (med(tc) * 1000).toFixed(0), (med(td) * 1000).toFixed(0)].join(';')); }
}
