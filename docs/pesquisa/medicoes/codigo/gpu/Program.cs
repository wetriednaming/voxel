using System.Diagnostics;
using System.Globalization;
using System.IO.Compression;
using System.Numerics;
using System.Runtime.InteropServices;

[StructLayout(LayoutKind.Sequential)] struct ChunkGpu { public Vector4 org; public uint f0, f1, f2, f3, f4, f5, f6, pad; }
[StructLayout(LayoutKind.Sequential)] struct Cmd { public uint n, inst, first; public int bv; public uint bi; }
record Cfg(string Nome, int Fmt, int Gul, int Modo, bool Dir = false, bool Ord = true, bool Sombra = false, int W = 1920, int H = 1080);

static unsafe class Program
{
    const int SX = 512, SY = 256, SZ = 512; const uint SEM = 20261229; static readonly double Ms = 1000.0 / Stopwatch.Frequency; static StreamWriter saida; static void Diga(string s) { Console.WriteLine(s); saida.WriteLine(s); } static string F(double v, int c = 3) => Est.N(v, c);
    static void Main(string[] a)
    {
        CultureInfo.CurrentCulture = CultureInfo.InvariantCulture; string dir = a[0]; int[] raios = a.Length > 1 ? a[1].Split(',').Select(int.Parse).ToArray() : new[] { 1, 3, 5 }; string filtro = a.Length > 2 ? a[2] : ""; int alto = a.Length > 3 ? int.Parse(a[3]) : 0; saida = new StreamWriter(Path.Combine(dir, $"gpu_raio{string.Join("-", raios.Select(r => r * 256))}_alt{alto}{(filtro == "" ? "" : "_" + filtro)}.txt")) { AutoFlush = true };
        GL.Iniciar(); Diga($"# {Marshal.PtrToStringAnsi((nint)GL.GetString(0x1F01))} | {Marshal.PtrToStringAnsi((nint)GL.GetString(0x1F02))} | .NET {Environment.Version} | janela oculta, alvo fora da tela, sem apresentacao");
        var m = new Mundo(SX, SY, SZ, SEM); m.Gerar(); m.Iluminar(); int CX = SX / 32, CY = SY / 32, CZ = SZ / 32, nc = CX * CY * CZ;
        // malhas: 0 = uma face por quad; 1 = gulosa (tipo + AO + luz)
        var mal = new ulong[2][][]; var ini = new uint[2][][]; var bufQ = new uint[2]; var total = new long[2]; uint maxq = 0;
        for (int g = 0; g < 2; g++)
        {
            var q = new ulong[nc][]; int gg = g; Parallel.For(0, nc, () => new Malha(), (i, _, w) => { w.Copiar(m, i % CX, i / (CX * CZ), i / CX % CZ); if (gg == 0) w.Bits(Malha.Chave.TipoAOLuz); else w.GulosoBinario(Malha.Chave.TipoAOLuz); q[i] = w.Saida.AsSpan(0, w.Qtd).ToArray(); return w; }, _ => { });
            mal[g] = q; total[g] = q.Sum(x => (long)x.Length); bufQ[g] = GL.Buffer((nint)(total[g] * 8), null, 0x100); ini[g] = new uint[nc][]; long o = 0;
            for (int i = 0; i < nc; i++) { var f = new uint[7]; f[0] = (uint)o; int k = 0; for (int d = 0; d < 6; d++) { while (k < q[i].Length && (int)(q[i][k] >> 25 & 7) == d) k++; f[d + 1] = (uint)(o + k); } if (k != q[i].Length) throw new Exception("ordem por direcao"); ini[g][i] = f; fixed (ulong* p = q[i]) if (q[i].Length > 0) GL.NamedBufferSubData(bufQ[g], (nint)(o * 8), q[i].Length * 8, p); o += q[i].Length; maxq = Math.Max(maxq, (uint)q[i].Length); }
        }
        Diga($"# quads no bloco de 512x512: sem fusao={total[0]} gulosa={total[1]}; memoria: 32B/vertice={F(total[0] * 128 / 1048576.0, 1)} MiB, 20B={F(total[0] * 80 / 1048576.0, 1)}, 8B/quad={F(total[0] * 8 / 1048576.0, 1)}, 8B/quad gulosa={F(total[1] * 8 / 1048576.0, 1)}");
        // indices 0,1,2,2,1,3 compartilhados
        var idx = new uint[maxq * 6]; for (uint i = 0; i < maxq; i++) { uint b = i * 4; int j = (int)i * 6; idx[j] = b; idx[j + 1] = b + 1; idx[j + 2] = b + 2; idx[j + 3] = b + 2; idx[j + 4] = b + 1; idx[j + 5] = b + 3; } uint ibo; fixed (uint* p = idx) ibo = GL.Buffer(idx.Length * 4, p, 0);
        var vao = new uint[3]; fixed (uint* p = vao) GL.CreateVertexArrays(3, p); foreach (uint v in vao) GL.VertexArrayElementBuffer(v, ibo); uint vb32 = 0, vb20 = 0;
        void Formatos() // só monta os formatos por vértice se algum caso precisar deles
        {
            vb32 = GL.Buffer((nint)(total[0] * 128), null, 0x100); vb20 = GL.Buffer((nint)(total[0] * 80), null, 0x100); long o = 0; var b32 = new byte[maxq * 128]; var b20 = new byte[maxq * 80];
            foreach (var q in mal[0]) { if (q.Length == 0) continue; fixed (byte* p32 = b32, p20 = b20) { for (int i = 0; i < q.Length; i++) for (int c = 0; c < 4; c++) { Vert(q[i], c, out var p, out float u, out float v, out uint tipo, out uint ao, out uint luz, out uint d); float* f = (float*)(p32 + (i * 4 + c) * 32); f[0] = p.X; f[1] = p.Y; f[2] = p.Z; f[3] = u; f[4] = v; byte* e = (byte*)(f + 5); e[0] = (byte)tipo; e[1] = (byte)ao; e[2] = (byte)luz; e[3] = (byte)d; byte* w = p20 + (i * 4 + c) * 20; ((ushort*)w)[0] = (ushort)(p.X * 1024); ((ushort*)w)[1] = (ushort)(p.Y * 1024); ((ushort*)w)[2] = (ushort)(p.Z * 1024); ((ushort*)w)[4] = (ushort)(u * 1024); ((ushort*)w)[5] = (ushort)(v * 1024); *(uint*)(w + 12) = *(uint*)e; } GL.NamedBufferSubData(vb32, (nint)(o * 128), q.Length * 128, p32); GL.NamedBufferSubData(vb20, (nint)(o * 80), q.Length * 80, p20); } o += q.Length; }
            void Attr(uint v, uint b, int passo, uint tp, byte norm, uint offUV, uint offD) { GL.VertexArrayVertexBuffer(v, 0, b, 0, passo); for (uint i = 0; i < 3; i++) { GL.EnableVertexArrayAttrib(v, i); GL.VertexArrayAttribBinding(v, i, 0); } GL.VertexArrayAttribFormat(v, 0, 3, tp, norm, 0); GL.VertexArrayAttribFormat(v, 1, 2, tp, norm, offUV); GL.VertexArrayAttribIFormat(v, 2, 4, 0x1401, offD); }
            Attr(vao[0], vb32, 32, 0x1406, 0, 12, 20); Attr(vao[1], vb20, 20, 0x1403, 1, 8, 12);
        }
        // alvo, textura e mapa de sombra
        uint fbo0, tc, td, ts, fs0; GL.CreateFramebuffers(1, &fbo0); uint fbo = fbo0; GL.CreateTextures(0x0DE1, 1, &tc); GL.TextureStorage2D(tc, 1, 0x8058, 2560, 1440); GL.CreateTextures(0x0DE1, 1, &td); GL.TextureStorage2D(td, 1, 0x8CAC, 2560, 1440); GL.NamedFramebufferTexture(fbo, 0x8CE0, tc, 0); GL.NamedFramebufferTexture(fbo, 0x8D00, td, 0);
        GL.CreateFramebuffers(1, &fs0); uint fs = fs0; GL.CreateTextures(0x0DE1, 1, &ts); GL.TextureStorage2D(ts, 1, 0x8CAC, 2048, 2048); GL.NamedFramebufferTexture(fs, 0x8D00, ts, 0); GL.NamedFramebufferDrawBuffer(fs, 0); GL.TextureParameteri(ts, 0x2801, 0x2601); GL.TextureParameteri(ts, 0x2800, 0x2601); GL.TextureParameteri(ts, 0x2802, 0x812F); GL.TextureParameteri(ts, 0x2803, 0x812F); GL.TextureParameteri(ts, 0x884C, 0x884E); GL.TextureParameteri(ts, 0x884D, 0x0203);
        if (GL.CheckNamedFramebufferStatus(fbo, 0x8D40) != 0x8CD5 || GL.CheckNamedFramebufferStatus(fs, 0x8D40) != 0x8CD5) throw new Exception("framebuffer incompleto"); uint tex = Textura();
        GL.ClipControl(0x8CA1, 0x935F); GL.Enable(0x0B71); GL.DepthFunc(0x0201); GL.ClearColor(0.55f, 0.70f, 0.90f, 1); GL.BindTextureUnit(0, tex); GL.BindTextureUnit(1, ts); GL.Checar("preparo");
        const uint VS = 0x8B31, FS = 0x8B30, CS = 0x91B9; var pg = new Dictionary<(int fmt, bool uni, bool som), uint>(); uint Prog(int fmt, bool uni, bool som) { if (!pg.TryGetValue((fmt, uni, som), out uint p)) { string v = fmt == 2 ? Sh.VertPull(uni) : Sh.VertAttr(uni); if (fmt == 1) v = v.Replace("aP+ORG", "aP*(65535.0/1024.0)+ORG").Replace("vec3(aUV,", "vec3(aUV*(65535.0/1024.0),"); pg[(fmt, uni, som)] = p = GL.Programa((VS, v), (FS, Sh.Frag(som))); } return p; }
        uint pSel = GL.Programa((CS, Sh.Selecao)), pCx = GL.Programa((VS, Sh.VertCaixa), (FS, Sh.FragCaixa)), pSo = GL.Programa((VS, Sh.VertSombra), (FS, Sh.FragVazio));
        // câmera na altura dos olhos de um jogador, sobre o terreno
        int h = SY - 1; while (!B.Opaco(m.Blocos[m.I(256, h, 256)])) h--; var cam = new Vector3(256.5f, h + 1 + 1.62f + alto, 256.5f); var mundo = filtro == "ritmo" ? m : null; m = null; GC.Collect(); Diga($"# camera em {cam} ({alto} blocos acima da altura dos olhos); campo de visao vertical 70 graus; 8 direcoes; cada caso = 8 x (40 de aquecimento + 120 medidos) quadros; ate 3 quadros em voo");
        var casos = new List<Cfg> {
            new("vazio (so limpar cor e profundidade)", 2, 0, -1),
            new("A 32B/vertice, 1 draw por chunk", 0, 0, 0), new("B = A + multi-draw indireto (CPU)", 0, 0, 1), new("C = B com 20B/vertice", 1, 0, 1), new("D = B com 8B/quad (vertex pulling)", 2, 0, 1),
            new("D sem ordenar por distancia", 2, 0, 1, Ord: false), new("E = D + malha gulosa", 2, 1, 1), new("F = D + selecao na GPU (compute)", 2, 0, 2), new("G = F + descarte por direcao da face", 2, 0, 2, Dir: true), new("H = G + oclusao em duas fases", 2, 0, 3, Dir: true), new("I = H + malha gulosa", 2, 1, 3, Dir: true), new("J = H + sombra 2048 com PCF 3x3", 2, 0, 3, Dir: true, Sombra: true),
            new("H em 960x540", 2, 0, 3, Dir: true, W: 960, H: 540), new("H em 2560x1440", 2, 0, 3, Dir: true, W: 2560, H: 1440) };
        if (filtro == "") Formatos(); else casos = casos.Where(c => filtro == "ritmo" || (filtro.Contains(c.Nome[0]) && c.W == 1920)).ToList(); GL.Checar("formatos");
        Diga("raio_blocos;caso;chunks_na_cena;chunks_desenhados;quads_desenhados;cpu_ms_mediana;cpu_ms_p99;gpu_ms_mediana;gpu_ms_p99;ms_por_quadro_medio;fps_equivalente");
        var fila = new nint[3]; var q2 = new uint[6]; fixed (uint* p = q2) GL.GenQueries(6, p); var rnd = new Random(3); bool aqueceu = false;
        foreach (int T in raios)
        {
            var tab = new ChunkGpu[3][]; for (int g = 0; g < 2; g++) { var l = new List<ChunkGpu>(); for (int tz = -(T / 2); tz <= T / 2; tz++) for (int tx = -(T / 2); tx <= T / 2; tx++) for (int i = 0; i < nc; i++) { var f = ini[g][i]; if (f[6] == f[0]) continue; l.Add(new ChunkGpu { org = new Vector4(i % CX * 32 + tx * SX, i / (CX * CZ) * 32, i / CX % CZ * 32 + tz * SZ, 0), f0 = f[0], f1 = f[1], f2 = f[2], f3 = f[3], f4 = f[4], f5 = f[5], f6 = f[6] }); } tab[g] = l.OrderBy(c => Vector3.DistanceSquared(new Vector3(c.org.X + 16, c.org.Y + 16, c.org.Z + 16), cam)).ToArray(); }
            tab[2] = tab[0].OrderBy(_ => rnd.Next()).ToArray(); var bt = new uint[3]; for (int i = 0; i < 3; i++) fixed (ChunkGpu* p = tab[i]) bt[i] = GL.Buffer(tab[i].Length * sizeof(ChunkGpu), p, 0);
            int nt = tab[0].Length; uint bCmd = GL.Buffer(nt * 80, null, 0), bCmd2 = GL.Buffer(nt * 80, null, 0), bN = GL.Buffer(16, null, 0x100), bN2 = GL.Buffer(16, null, 0x100), bV = GL.Buffer(nt * 4, null, 0x100), bE = GL.Buffer(nt * 4, null, 0x100), bL = GL.Buffer(nt * 4 + 16, null, 0x100), bNs = GL.Buffer(16, null, 0x100), bCs = GL.Buffer(nt * 80, null, 0), bRing = GL.Buffer(nt * 20 * 3, null, 2 | 0x40 | 0x80); Cmd* ring = (Cmd*)GL.MapNamedBufferRange(bRing, 0, nt * 20 * 3, 2 | 0x40 | 0x80); uint quadro = 10;
            var proj = Matrix4x4.CreatePerspectiveFieldOfView(70 * MathF.PI / 180, 16f / 9, 0.25f, 3000); var sol = Vector3.Normalize(new Vector3(0.45f, -0.8f, 0.3f)); var vs = Matrix4x4.CreateLookAt(cam - sol * 420, cam, Vector3.UnitY) * Matrix4x4.CreateOrthographic(512, 512, 1, 900); var pls = stackalloc Vector4[6]; Planos(vs, pls); var pl = stackalloc Vector4[6];
            void Selecionar(uint fase, Vector4* pp, uint cmd, uint n, uint tb, bool dirr, int tt) { GL.ClearNamedBufferData(n, 0x8236, 0x8D94, 0x1405, null); GL.UseProgram(pSel); GL.BindBufferBase(0x90D2, 1, tb); GL.BindBufferBase(0x90D2, 2, cmd); GL.BindBufferBase(0x90D2, 3, n); GL.Uniform4fv(0, 6, (float*)pp); GL.Uniform1ui(6, (uint)tt); GL.Uniform1ui(7, fase); GL.Uniform1ui(8, quadro); GL.Uniform3f(9, cam.X, cam.Y, cam.Z); GL.Uniform1ui(10, dirr ? 1u : 0); GL.DispatchCompute((uint)(tt + 63) / 64, 1, 1); GL.MemoryBarrier(0x2040); }
            void Indireto(uint cmd, uint n, int max) { GL.BindBuffer(0x8F3F, cmd); GL.BindBuffer(0x80EE, n); GL.MultiDrawElementsIndirectCount(4, 0x1405, null, 0, max, 0); }
            double Quadro(Cfg c, Matrix4x4 vp, ref int vis, ref long qv)
            {
                quadro++; int s = (int)(quadro % 3); if (fila[s] != 0) { GL.ClientWaitSync(fila[s], 1, 5_000_000_000); GL.DeleteSync(fila[s]); fila[s] = 0; }
                long t0 = Stopwatch.GetTimestamp(); int k = c.Ord ? c.Gul : 2; var tb = tab[k]; GL.QueryCounter(q2[s * 2], 0x8E28); Planos(vp, pl); GL.BindBufferBase(0x90D2, 0, bufQ[c.Gul]);
                if (c.Sombra) { Selecionar(0, pls, bCs, bNs, bt[k], false, tb.Length); GL.BindFramebuffer(0x8D40, fs); GL.Viewport(0, 0, 2048, 2048); GL.Clear(0x100); GL.UseProgram(pSo); Mat(0, vs); GL.BindVertexArray(vao[2]); GL.Enable(0x0B44); GL.Enable(0x8037); GL.PolygonOffset(2, 4); Indireto(bCs, bNs, tb.Length); GL.Disable(0x8037); }
                GL.BindFramebuffer(0x8D40, fbo); GL.Viewport(0, 0, c.W, c.H); GL.Clear(0x4100);
                if (c.Modo >= 0)
                {
                    uint pr = Prog(c.Fmt, c.Modo == 0, c.Sombra); void Preparar() { GL.UseProgram(pr); Mat(0, vp); GL.Uniform3f(3, cam.X, cam.Y, cam.Z); if (c.Sombra) Mat(2, vs); GL.BindVertexArray(vao[c.Fmt]); GL.Enable(0x0B44); GL.BindBufferBase(0x90D2, 1, bt[k]); }
                    if (c.Modo == 0) { Preparar(); vis = 0; qv = 0; for (int i = 0; i < tb.Length; i++) { ref var e = ref tb[i]; if (!Dentro(pl, e.org)) continue; uint n = e.f6 - e.f0; GL.Uniform3f(1, e.org.X, e.org.Y, e.org.Z); GL.DrawElementsBaseVertex(4, (int)n * 6, 0x1405, null, (int)e.f0 * 4); vis++; qv += n; } }
                    else if (c.Modo == 1) { Preparar(); Cmd* r = ring + s * nt; int n = 0; qv = 0; for (int i = 0; i < tb.Length; i++) { ref var e = ref tb[i]; if (!Dentro(pl, e.org)) continue; uint q = e.f6 - e.f0; r[n++] = new Cmd { n = q * 6, inst = 1, first = 0, bv = (int)e.f0 * 4, bi = (uint)i }; qv += q; } vis = n; GL.BindBuffer(0x8F3F, bRing); GL.MultiDrawElementsIndirect(4, 0x1405, (void*)((long)s * nt * 20), n, 0); }
                    else if (c.Modo == 2) { Selecionar(0, pl, bCmd, bN, bt[k], c.Dir, tb.Length); Preparar(); Indireto(bCmd, bN, tb.Length * 4); }
                    else
                    {
                        uint* z = stackalloc uint[] { 14, 0, 0, 0 }; GL.NamedBufferSubData(bL, 0, 16, z); GL.BindBufferBase(0x90D2, 4, bV); GL.BindBufferBase(0x90D2, 5, bE); GL.BindBufferBase(0x90D2, 6, bL); Selecionar(1, pl, bCmd, bN, bt[k], c.Dir, tb.Length); Preparar(); Indireto(bCmd, bN, tb.Length * 4);
                        GL.UseProgram(pCx); Mat(0, vp); GL.Uniform1ui(8, quadro); GL.Disable(0x0B44); GL.ColorMask(0, 0, 0, 0); GL.DepthMask(0); GL.BindBuffer(0x8F3F, bL); GL.DrawArraysIndirect(5, null); GL.ColorMask(1, 1, 1, 1); GL.DepthMask(1); GL.MemoryBarrier(0x2000);
                        Selecionar(2, pl, bCmd2, bN2, bt[k], c.Dir, tb.Length); Preparar(); Indireto(bCmd2, bN2, tb.Length * 4);
                    }
                }
                GL.QueryCounter(q2[s * 2 + 1], 0x8E28); fila[s] = GL.FenceSync(0x9117, 0); GL.Flush(); return (Stopwatch.GetTimestamp() - t0) * Ms;
            }
            if (filtro == "ritmo") { Ritmo(); return; }
            // Estabilidade: intervalo entre quadros com envio de malhas e com threads de meshing ao fundo
            void Ritmo()
            {
                var c = casos.First(x => x.Nome.StartsWith("H = ")); const int MB = 1 << 20; uint destino = GL.Buffer(256 * MB, null, 0), palco = GL.Buffer(96 * MB, null, 2 | 0x40 | 0x80); byte* pp = (byte*)GL.MapNamedBufferRange(palco, 0, 96 * MB, 2 | 0x40 | 0x80); var com = mal[0].Where(q => q.Length > 0).ToArray(); var rr = new Random(1);
                var alvos = Enumerable.Range(0, nc).Where(i => mal[0][i].Length > 0).ToArray(); Diga("caso;quadros;ms_mediana;ms_p99;ms_p99,9;ms_max;fps_medio;1%_low;0,1%_low;chunks_malhados_por_s;MiB_enviados_por_quadro");
                void Medir(string nome, int envios, int th, ThreadPriority pr, int quadros)
                {
                    bool parar = false; long feitos = 0; var ts2 = Enumerable.Range(0, th).Select(i => new Thread(() => { var w = new Malha(); int k = i * 37; while (!Volatile.Read(ref parar)) { int j = alvos[k++ % alvos.Length]; w.Copiar(mundo, j % CX, j / (CX * CZ), j / CX % CZ); w.Bits(Malha.Chave.TipoAOLuz); Interlocked.Increment(ref feitos); } }) { IsBackground = true, Priority = pr }).ToArray(); foreach (var x in ts2) x.Start();
                    var dt = new double[quadros]; int vis = 0; long qv = 0, bytes = 0; var vp0 = Vista(0) * proj; for (int f = 0; f < 300; f++) Quadro(c, vp0, ref vis, ref qv); long f0 = Interlocked.Read(ref feitos), ini0 = Stopwatch.GetTimestamp(), ant = ini0;
                    for (int f = 0; f < quadros; f++)
                    {
                        if (envios > 0) { nint o = (nint)(quadro % 3) * 32 * MB; for (int e = 0; e < envios; e++) { var q = com[rr.Next(com.Length)]; int n = q.Length * 8; if (o % (32 * MB) + n > 32 * MB - 1) break; fixed (ulong* s = q) Buffer.MemoryCopy(s, pp + o, n, n); GL.CopyNamedBufferSubData(palco, destino, o, (nint)rr.Next(0, 250) * MB + 4096 * (e % 64), n); o += n; bytes += n; } }
                        Quadro(c, Vista(f / 200 % 8) * proj, ref vis, ref qv); long ag = Stopwatch.GetTimestamp(); dt[f] = (ag - ant) * Ms; ant = ag;
                    }
                    double seg = (ant - ini0) * Ms / 1000; long fe = Interlocked.Read(ref feitos) - f0; Volatile.Write(ref parar, true); foreach (var x in ts2) x.Join(); Array.Sort(dt); double Low(double fr) { int n = Math.Max(1, (int)(quadros * fr)); return 1000 / dt[^n..].Average(); }
                    Diga($"{nome};{quadros};{F(Est.P(dt, .5))};{F(Est.P(dt, .99))};{F(Est.P(dt, .999))};{F(dt[^1])};{F(quadros / seg, 0)};{F(Low(.01), 0)};{F(Low(.001), 0)};{F(fe / seg, 0)};{F(bytes / 1048576.0 / quadros, 2)}");
                }
                var N = ThreadPriority.Normal; Medir("aquecimento (descartar)", 0, 0, N, 3000);
                foreach (int rod in new[] { 1, 2 }) { Medir($"r{rod} sem trabalho ao fundo", 0, 0, N, 10000); Medir($"r{rod} envia 8 malhas por quadro", 8, 0, N, 8000); Medir($"r{rod} envia 64 malhas por quadro", 64, 0, N, 5000); foreach (int t in new[] { 4, 6, 10, 12, 24 }) Medir($"r{rod} {t} threads de meshing, prioridade normal", 0, t, N, 8000); Medir($"r{rod} 10 threads, prioridade baixa", 0, 10, ThreadPriority.Lowest, 8000); Medir($"r{rod} 12 threads, prioridade baixa", 0, 12, ThreadPriority.Lowest, 8000); }
                GL.Checar("ritmo");
            }
            foreach (var c in casos)
            {
                var cpu = new List<double>(); var gpu = new List<double>(); double parede = 0; long sv = 0, sq = 0; if (!aqueceu) { aqueceu = true; var tq = Stopwatch.StartNew(); int v0 = 0; long q0 = 0; while (tq.ElapsedMilliseconds < 1500) Quadro(casos[^1], Vista(0) * proj, ref v0, ref q0); }
                for (int d = 0; d < 8; d++)
                {
                    var vp = Vista(d) * proj; int vis = 0; long qv = 0; var tq = Stopwatch.StartNew(); int med = 0;
                    for (int f = 0; f < 160; f++) { if (f == 40) tq.Restart(); double t = Quadro(c, vp, ref vis, ref qv); int s = (int)((quadro + 1) % 3); if (f >= 43) { cpu.Add(t); GL.ClientWaitSync(fila[s], 1, 5_000_000_000); ulong a0, a1; GL.GetQueryObjectui64v(q2[s * 2], 0x8866, &a0); GL.GetQueryObjectui64v(q2[s * 2 + 1], 0x8866, &a1); gpu.Add((a1 - a0) / 1e6); } if (f >= 40) med++; }
                    parede += tq.Elapsed.TotalMilliseconds / med / 8; if (c.Modo >= 2) { uint* r = stackalloc uint[4]; GL.Finish(); GL.GetNamedBufferSubData(bN, 0, 16, r); vis = (int)r[2]; qv = r[1]; if (c.Modo == 3) { GL.GetNamedBufferSubData(bN2, 0, 16, r); vis += (int)r[2]; qv += r[1]; } } sv += vis; sq += qv;
                    if (d == 0 && T == raios[^1] && c.W == 1920 && (c.Nome[0] is 'A' or 'I' or 'J')) Png(Path.Combine(dir, $"cena_{c.Nome[0]}_raio{T * 256}_alt{alto}.png"), fbo, c.W, c.H);
                }
                GL.Checar(c.Nome); var oc = cpu.ToArray(); var og = gpu.ToArray(); Array.Sort(oc); Array.Sort(og); Diga($"{T * 256};{c.Nome};{(c.Modo < 0 ? 0 : tab[c.Gul].Length)};{sv / 8};{sq / 8};{F(Est.P(oc, .5))};{F(Est.P(oc, .99))};{F(Est.P(og, .5))};{F(Est.P(og, .99))};{F(parede)};{F(1000 / parede, 0)}");
            }
        }
        Matrix4x4 Vista(int d) { float y = d * MathF.PI / 4 + 0.2f, p = -0.08f; var f = new Vector3(MathF.Cos(p) * MathF.Cos(y), MathF.Sin(p), MathF.Cos(p) * MathF.Sin(y)); return Matrix4x4.CreateLookAt(cam, cam + f, Vector3.UnitY); }
    }
    static void Mat(int loc, Matrix4x4 m) => GL.UniformMatrix4fv(loc, 1, 0, (float*)&m);
    static void Planos(Matrix4x4 m, Vector4* p) { var c0 = new Vector4(m.M11, m.M21, m.M31, m.M41); var c1 = new Vector4(m.M12, m.M22, m.M32, m.M42); var c2 = new Vector4(m.M13, m.M23, m.M33, m.M43); var c3 = new Vector4(m.M14, m.M24, m.M34, m.M44); p[0] = c3 + c0; p[1] = c3 - c0; p[2] = c3 + c1; p[3] = c3 - c1; p[4] = c2; p[5] = c3 - c2; }
    static bool Dentro(Vector4* p, Vector4 o) { float x = o.X + 16, y = o.Y + 16, z = o.Z + 16; for (int k = 0; k < 6; k++) { var q = p[k]; if (q.X * x + q.Y * y + q.Z * z + q.W < -16 * (MathF.Abs(q.X) + MathF.Abs(q.Y) + MathF.Abs(q.Z))) return false; } return true; }
    static void Vert(ulong q, int c, out Vector3 p, out float u, out float v, out uint tipo, out uint ao, out uint luz, out uint d)
    {   // mesma decodificação do shader, para montar os formatos por vértice
        uint a = (uint)q, b = (uint)(q >> 32); d = a >> 25 & 7; uint e = d >> 1; bool flip = (e != 2) == ((d & 1) == 0); uint ku = (uint)(c & 1) ^ (flip ? 1u : 0), kv = (uint)c >> 1; p = new Vector3(a & 31, a >> 5 & 31, a >> 10 & 31); u = ku * ((a >> 15 & 31) + 1); v = kv * ((a >> 20 & 31) + 1); if ((d & 1) == 0) { if (e == 0) p.X++; else if (e == 1) p.Y++; else p.Z++; }
        if (e == 0) { p.Z += u; p.Y += v; } else if (e == 1) { p.X += u; p.Z += v; } else { p.X += u; p.Y += v; } tipo = b & 1023; ao = b >> (int)(10 + 2 * (ku + 2 * kv)) & 3; luz = b >> 18 & 255;
    }
    static uint Textura()
    {
        uint t; GL.CreateTextures(0x8C1A, 1, &t); GL.TextureStorage3D(t, 5, 0x8058, 16, 16, 32); var px = new byte[16 * 16 * 4]; var r = new Random(5); uint[] cor = { 0, 0x7d7d7d, 0x79553a, 0x5d9b3c, 0xdbcfa0, 0, 0x6b5232, 0x3f7a2a, 0x8a8f94, 0xc9a27a, 0xe0c84a, 0xb0482f, 0x4ad0d8, 0x2f55c0, 0x3fae5a, 0x2b2b2b, 0x9a6b58, 0xc9c9cc, 0x8c8c8e, 0x86817d, 0x3a3a3a, 0x4a4a50 };
        for (int l = 0; l < 32; l++) { uint c = l < cor.Length ? cor[l] : 0xff00ff; for (int i = 0; i < 256; i++) { float k = 0.78f + 0.3f * r.NextSingle(); px[i * 4] = (byte)Math.Min(255, (c >> 16 & 255) * k); px[i * 4 + 1] = (byte)Math.Min(255, (c >> 8 & 255) * k); px[i * 4 + 2] = (byte)Math.Min(255, (c & 255) * k); px[i * 4 + 3] = 255; } fixed (byte* p = px) GL.TextureSubImage3D(t, 0, 0, 0, l, 16, 16, 1, 0x1908, 0x1401, p); }
        GL.GenerateTextureMipmap(t); GL.TextureParameteri(t, 0x2801, 0x2702); GL.TextureParameteri(t, 0x2800, 0x2600); GL.TextureParameteri(t, 0x2802, 0x2901); GL.TextureParameteri(t, 0x2803, 0x2901); return t;
    }
    static void Png(string arq, uint fbo, int w, int h)
    {
        var px = new byte[w * h * 4]; GL.BindFramebuffer(0x8D40, fbo); fixed (byte* p = px) GL.ReadPixels(0, 0, w, h, 0x1908, 0x1401, p); var raw = new byte[(w * 3 + 1) * h]; for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) { int s = ((h - 1 - y) * w + x) * 4, d = y * (w * 3 + 1) + 1 + x * 3; raw[d] = px[s]; raw[d + 1] = px[s + 1]; raw[d + 2] = px[s + 2]; }
        using var ms = new MemoryStream(); using (var z = new ZLibStream(ms, CompressionLevel.Optimal, true)) z.Write(raw); using var o = File.Create(arq); o.Write(new byte[] { 0x89, 0x50, 0x4E, 0x47, 13, 10, 26, 10 });
        void Bloco(string t, byte[] d) { var b = new byte[4 + d.Length]; for (int i = 0; i < 4; i++) b[i] = (byte)t[i]; d.CopyTo(b, 4); uint c = 0xFFFFFFFF; foreach (byte v in b) { c ^= v; for (int k = 0; k < 8; k++) c = (c & 1) != 0 ? c >> 1 ^ 0xEDB88320 : c >> 1; } c ^= 0xFFFFFFFF; void U(uint v) => o.Write(new[] { (byte)(v >> 24), (byte)(v >> 16), (byte)(v >> 8), (byte)v }); U((uint)d.Length); o.Write(b); U(c); }
        Bloco("IHDR", new byte[] { (byte)(w >> 24), (byte)(w >> 16), (byte)(w >> 8), (byte)w, (byte)(h >> 24), (byte)(h >> 16), (byte)(h >> 8), (byte)h, 8, 2, 0, 0, 0 }); Bloco("IDAT", ms.ToArray()); Bloco("IEND", Array.Empty<byte>());
    }
}
