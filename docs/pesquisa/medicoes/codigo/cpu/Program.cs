using System.Diagnostics;
using System.Globalization;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

static unsafe partial class Program
{
    const int SX = 512, SY = 256, SZ = 512; const uint SEM = 20261229; static readonly double MsTick = 1000.0 / Stopwatch.Frequency; static StreamWriter saida;
    static void Diga(string s) { Console.WriteLine(s); saida?.WriteLine(s); }
    static string F(double v, int c = 2) => Est.N(v, c);

    static void Main(string[] a)
    {
        CultureInfo.CurrentCulture = CultureInfo.InvariantCulture; string modo = a.Length > 0 ? a[0] : "tudo"; string dir = a.Length > 1 ? a[1] : "."; Directory.CreateDirectory(dir);
        saida = new StreamWriter(Path.Combine(dir, modo + ".txt")) { AutoFlush = true };
        Diga($"# modo={modo} .NET={Environment.Version} AVX2={System.Runtime.Intrinsics.X86.Avx2.IsSupported} threads={Environment.ProcessorCount} semente={SEM} mundo={SX}x{SY}x{SZ}");
        if (modo == "ffi") { Ffi(); return; }
        if (modo == "geracao") { Geracao(); return; }
        var t = Stopwatch.StartNew(); var m = new Mundo(SX, SY, SZ, SEM); m.Gerar(); double tg = t.Elapsed.TotalMilliseconds; t.Restart(); m.Iluminar(); Diga($"# geracao={F(tg, 0)} ms (12 threads) iluminacao={F(t.Elapsed.TotalMilliseconds, 0)} ms (1 thread, busca em largura do mundo inteiro)");
        if (modo == "repr") Repr(m); else if (modo == "malha") MalhaBench(m); else if (modo == "threads") Threads(m); else if (modo == "dump") Despejar(m, dir); else if (modo == "mundo") Descrever(m);
    }

    // Tempo por chunk com o número de threads controlado. O hash confirma que o mundo sai igual em todos os casos.
    static void Geracao()
    {
        const int Rodadas = 7; int chunks = SX / 32 * (SY / 32) * (SZ / 32); var m = new Mundo(SX, SY, SZ, SEM); m.Gerar(); m.Iluminar();
        Diga($"etapa;threads;ms_mediana;ms_min;ms_max;ms_por_chunk;hash  (mediana de {Rodadas} rodadas depois de uma de aquecimento; {chunks} chunks de 32)");
        void Medir(string etapa, int T, Action f)
        {
            var l = new List<double>(); for (int r = 0; r < Rodadas; r++) { long t = Stopwatch.GetTimestamp(); f(); l.Add((Stopwatch.GetTimestamp() - t) * MsTick); }
            ulong h = 14695981039346656037; foreach (ushort b in m.Blocos) h = (h ^ b) * 1099511628211;
            double med = Est.Mediana(l); Diga($"{etapa};{T};{F(med, 0)};{F(l.Min(), 0)};{F(l.Max(), 0)};{F(med / chunks, 3)};{h:x16}");
        }
        foreach (int T in new[] { 1, 2, 4, 6, 12 }) { Mundo.Paralelo = new ParallelOptions { MaxDegreeOfParallelism = T }; Medir("gerar", T, m.Gerar); }
        Medir("iluminar", 1, m.Iluminar);
    }

    static void Descrever(Mundo m)
    {
        var h = new long[32]; long op = 0; foreach (var b in m.Blocos) { h[b]++; if (B.Opaco(b)) op++; } Diga("tipo;blocos;pct"); for (int i = 0; i < 32; i++) if (h[i] > 0) Diga($"{i};{h[i]};{F(100.0 * h[i] / m.Blocos.Length, 3)}"); Diga($"opacos;{op};{F(100.0 * op / m.Blocos.Length)}");
        foreach (int log in new[] { 4, 5, 6 }) { int n = 1 << log, tot = 0; var cont = new SortedDictionary<int, int>(); var s = new HashSet<ushort>(); var d = new ushort[n * n * n]; for (int cy = 0; cy < SY / n; cy++) for (int cz = 0; cz < SZ / n; cz++) for (int cx = 0; cx < SX / n; cx++) { Extrair(m, cx, cy, cz, log, d); s.Clear(); foreach (var b in d) s.Add(b); int k = PaletaUtil.BitsPot(s.Count); cont[k] = cont.GetValueOrDefault(k) + 1; tot++; } Diga($"chunk {n}: " + string.Join(", ", cont.Select(k => $"{k.Key} bits={F(100.0 * k.Value / tot, 1)}%"))); }
    }
    static void Extrair(Mundo m, int cx, int cy, int cz, int log, ushort[] d) { int n = 1 << log; for (int y = 0; y < n; y++) for (int z = 0; z < n; z++) m.Blocos.AsSpan(m.I(cx * n, cy * n + y, cz * n + z), n).CopyTo(d.AsSpan(((y << log) + z) << log, n)); }

    // ---------- 1. Representação ----------
    static ushort Consumir; static readonly ushort[] Troca = { B.Ar, B.Pedra, B.Terra, 30, 31 };
    static void Repr(Mundo m)
    {
        var rnd = new Random(7); int np = 1 << 20; var uni = new int[np]; var passeio = new int[np]; int x = 0, y = 0, z = 0;
        for (int i = 0; i < np; i++) { uni[i] = rnd.Next(SX) | rnd.Next(SZ) << 10 | rnd.Next(SY) << 20; if (i % 4096 == 0) { x = rnd.Next(SX); y = rnd.Next(60, 140); z = rnd.Next(SZ); } switch (rnd.Next(6)) { case 0: x = Math.Min(x + 1, SX - 1); break; case 1: x = Math.Max(x - 1, 0); break; case 2: y = Math.Min(y + 1, SY - 1); break; case 3: y = Math.Max(y - 1, 0); break; case 4: z = Math.Min(z + 1, SZ - 1); break; default: z = Math.Max(z - 1, 0); break; } passeio[i] = x | z << 10 | y << 20; }
        Diga("chunk;representacao;MB_mundo;bytes_por_bloco;ns_leitura_uniforme;ns_leitura_passeio;ns_bloco_desempacotar;us_codificar_chunk;ns_escrita_primeiras_200k;ns_escrita_seguintes_200k;bytes_por_bloco_apos_200k_edicoes");
        foreach (int log in new[] { 4, 5, 6 }) { Um<Denso>(m, "densa_u16", log, uni, passeio); Um<PaletaPot>(m, "paleta_potencia2", log, uni, passeio); Um<PaletaExata>(m, "paleta_bits_exatos", log, uni, passeio); if (log < 6) Um<RleColuna>(m, "rle_coluna", log, uni, passeio); Um<Octree>(m, "octree_ponteiros", log, uni, passeio); }
        Diga("\nestados_aleatorios;densa;paleta_pot2;paleta_exata;rle_coluna;octree  (bytes por bloco, chunk 32, pior caso: tipo sorteado por bloco)");
        foreach (int k in new[] { 1, 2, 4, 16, 64, 256, 1024 }) { var d = new ushort[32768]; for (int i = 0; i < d.Length; i++) d[i] = (ushort)rnd.Next(k); string T<R>() where R : struct, IRep { var r = new R(); try { r.Codificar(d, 5); return F(r.Bytes / 32768.0, 3); } catch (OverflowException) { return "estoura"; } } Diga($"{k};{T<Denso>()};{T<PaletaPot>()};{T<PaletaExata>()};{T<RleColuna>()};{T<Octree>()}"); }
    }
    static void Um<R>(Mundo m, string nome, int log, int[] uni, int[] passeio) where R : struct, IRep
    {
        int n = 1 << log, CX = SX / n, CY = SY / n, CZ = SZ / n; var ch = new R[CX * CY * CZ]; var d = new ushort[n * n * n]; long tc = 0;
        for (int cy = 0; cy < CY; cy++) for (int cz = 0; cz < CZ; cz++) for (int cx = 0; cx < CX; cx++) { Extrair(m, cx, cy, cz, log, d); long t0 = Stopwatch.GetTimestamp(); ch[(cy * CZ + cz) * CX + cx].Codificar(d, log); tc += Stopwatch.GetTimestamp() - t0; }
        for (int i = 0; i < 2000; i++) { int p = uni[i]; int px = p & 1023, pz = p >> 10 & 1023, py = p >> 20; if (Ler(ch, p, log, CX, CZ) != m.Blocos[m.I(px, py, pz)]) throw new Exception("leitura errada: " + nome); }
        long bytes = 0; foreach (ref var c in ch.AsSpan()) bytes += c.Bytes; GC.Collect(); GC.WaitForPendingFinalizers();
        double lu = Melhor(5, () => Cadeia(ch, uni, log, CX, CZ, 4_000_000)) * 1e6 / 4e6, lp = Melhor(5, () => Cadeia(ch, passeio, log, CX, CZ, 8_000_000)) * 1e6 / 8e6;
        double un = Melhor(3, () => { for (int i = 0; i < ch.Length; i++) ch[i].Desempacotar(d); }) * 1e6 / m.Blocos.Length;
        int ne = 200_000; double Escritas(int ini) { long t = Stopwatch.GetTimestamp(); for (int i = 0; i < ne; i++) { int p = uni[i + ini]; int px = p & 1023, pz = p >> 10 & 1023, py = p >> 20, mk = n - 1; ch[((py >> log) * CZ + (pz >> log)) * CX + (px >> log)].Escrever((((py & mk) << log) + (pz & mk) << log) + (px & mk), Troca[i % 5]); } return (Stopwatch.GetTimestamp() - t) * MsTick * 1e6 / ne; }
        double e1 = Escritas(5000);
        long b2 = 0; foreach (ref var c in ch.AsSpan()) b2 += c.Bytes; double e2 = Escritas(300_000), tot = m.Blocos.Length;
        Diga($"{n};{nome};{F(bytes / 1048576.0)};{F(bytes / tot, 4)};{F(lu)};{F(lp)};{F(un, 3)};{F(tc * MsTick * 1000 / ch.Length, 1)};{F(e1, 1)};{F(e2, 1)};{F(b2 / tot, 4)}");
    }
    [MethodImpl(MethodImplOptions.AggressiveInlining)] static ushort Ler<R>(R[] ch, int p, int log, int CX, int CZ) where R : struct, IRep { int x = p & 1023, z = p >> 10 & 1023, y = p >> 20, m = (1 << log) - 1; return ch[((y >> log) * CZ + (z >> log)) * CX + (x >> log)].Ler((((y & m) << log) + (z & m) << log) + (x & m)); }
    [MethodImpl(MethodImplOptions.NoInlining)] static void Cadeia<R>(R[] ch, int[] pos, int log, int CX, int CZ, int n) where R : struct, IRep { int k = 0, mk = pos.Length - 1; ushort v = 0; for (int i = 0; i < n; i++) { v = Ler(ch, pos[k], log, CX, CZ); k = (k + 1 + (v >> 15)) & mk; } Consumir = v; }
    static double Melhor(int rep, Action f) { var l = new List<double>(); for (int i = 0; i < rep; i++) { long t = Stopwatch.GetTimestamp(); f(); l.Add((Stopwatch.GetTimestamp() - t) * MsTick); } return Est.Mediana(l); }

    // ---------- 2. Malha ----------
    static List<(int, int, int)> Internos(Mundo m, int minFaces = 1) { var l = new List<(int, int, int)>(); var w = new Malha(); for (int cy = 0; cy < SY / 32; cy++) for (int cz = 1; cz < SZ / 32 - 1; cz++) for (int cx = 1; cx < SX / 32 - 1; cx++) { w.Copiar(m, cx, cy, cz); w.Bits(Malha.Chave.Tipo); if (w.Qtd >= minFaces) l.Add((cx, cy, cz)); } return l; }
    static void MalhaBench(Mundo m)
    {
        var cs = Internos(m); Diga($"# chunks internos com pelo menos uma face: {cs.Count}"); var w = new Malha(); var ref0 = new Dictionary<(int, int, int), long>();
        Diga("algoritmo;chave_de_fusao;quads_total;quads_por_chunk;reducao_vs_faces;us_mediana;us_p99;us_media  (tempo de cada chunk = mediana de 5 rodadas intercaladas)");
        var cfg = new List<(string nome, Malha.Chave k, Action<Malha> f)>();
        foreach (Malha.Chave k0 in Enum.GetValues<Malha.Chave>()) { var k = k0; cfg.Add(("ingenuo", k, x => x.Ingenuo(k))); cfg.Add(("bits_sem_fusao", k, x => x.Bits(k))); cfg.Add(("guloso_escalar", k, x => x.GulosoEscalar(k))); cfg.Add(("guloso_binario", k, x => x.GulosoBinario(k))); }
        const int R = 5; int nc = cs.Count; var tempo = new double[cfg.Count + 1, nc, R]; var quads = new long[cfg.Count];
        for (int r = -1; r < R; r++) for (int c = 0; c < nc; c++)
        {
            var (x, y, z) = cs[c]; long t = Stopwatch.GetTimestamp(); w.Copiar(m, x, y, z); if (r >= 0) tempo[cfg.Count, c, r] = (Stopwatch.GetTimestamp() - t) * MsTick * 1000;
            for (int j = 0; j < cfg.Count; j++)
            {
                int q = (j + c + r + 1) % cfg.Count; t = Stopwatch.GetTimestamp(); cfg[q].f(w); double us = (Stopwatch.GetTimestamp() - t) * MsTick * 1000; if (r >= 0) { tempo[q, c, r] = us; continue; }
                quads[q] += w.Qtd; long area = 0; for (int i = 0; i < w.Qtd; i++) { ulong v = w.Saida[i]; area += (long)((v >> 15 & 31) + 1) * (long)((v >> 20 & 31) + 1); } if (!ref0.TryAdd((x, y, z), area) && ref0[(x, y, z)] != area) throw new Exception("area coberta difere: " + cfg[q].nome);
            }
        }
        for (int q = 0; q <= cfg.Count; q++) { var o = new double[nc]; var tmp = new double[R]; for (int c = 0; c < nc; c++) { for (int r = 0; r < R; r++) tmp[r] = tempo[q, c, r]; Array.Sort(tmp); o[c] = tmp[R / 2]; } Array.Sort(o); string fim = $"{F(Est.P(o, .5), 1)};{F(Est.P(o, .99), 1)};{F(o.Average(), 1)}"; Diga(q == cfg.Count ? $"copiar_borda_34;-;-;-;-;{fim}" : $"{cfg[q].nome};{cfg[q].k};{quads[q]};{F((double)quads[q] / nc, 0)};{F((double)quads[0] / quads[q])}x;{fim}"); }
    }

    // ---------- 3. Threads ----------
    static void Threads(Mundo m)
    {
        var cs = Internos(m); int[] nt = { 1, 2, 3, 4, 5, 6, 8, 10, 12 }; Diga($"# {cs.Count} chunks por passada; cada valor = mediana de 5 rodadas de 2 passadas");
        Diga("carga;" + string.Join(";", nt.Select(x => x + "t")) + "  (chunks por segundo; entre parenteses, ganho sobre 1 thread)");
        object global = new(); var rw = new ReaderWriterLockSlim[16 * 8 * 16]; for (int i = 0; i < rw.Length; i++) rw[i] = new ReaderWriterLockSlim();
        void Rodar(string nome, Action<Malha, (int, int, int)> f)
        {
            var res = new List<double>(); foreach (int T in nt) { var am = new List<double>(); var ws = Enumerable.Range(0, T).Select(_ => new Malha()).ToArray(); for (int r = 0; r < 5; r++) { int prox = -1, tot = cs.Count * 2; using var largada = new Barrier(T + 1); var th = new Thread[T]; for (int i = 0; i < T; i++) { var w = ws[i]; th[i] = new Thread(() => { largada.SignalAndWait(); int k; while ((k = Interlocked.Increment(ref prox)) < tot) f(w, cs[k % cs.Count]); }); th[i].Start(); } largada.SignalAndWait(); long t0 = Stopwatch.GetTimestamp(); foreach (var h in th) h.Join(); am.Add(tot / ((Stopwatch.GetTimestamp() - t0) * MsTick / 1000)); } res.Add(Est.Mediana(am)); }
            Diga(nome + ";" + string.Join(";", res.Select(v => $"{F(v, 0)} ({F(v / res[0])}x)")));
        }
        Rodar("copia_sem_trava+guloso_binario", (w, c) => { w.Copiar(m, c.Item1, c.Item2, c.Item3); w.GulosoBinario(Malha.Chave.TipoAOLuz); });
        Rodar("copia_sem_trava+bits_sem_fusao", (w, c) => { w.Copiar(m, c.Item1, c.Item2, c.Item3); w.Bits(Malha.Chave.TipoAOLuz); });
        Rodar("trava_global_na_copia+guloso_binario", (w, c) => { lock (global) w.Copiar(m, c.Item1, c.Item2, c.Item3); w.GulosoBinario(Malha.Chave.TipoAOLuz); });
        Rodar("trava_global_na_tarefa_inteira", (w, c) => { lock (global) { w.Copiar(m, c.Item1, c.Item2, c.Item3); w.GulosoBinario(Malha.Chave.TipoAOLuz); } });
        Rodar("27_travas_de_leitura_na_copia+guloso_binario", (w, c) =>
        {
            var (x, y, z) = c; int I(int d) => (Math.Clamp(y + d / 9 - 1, 0, 7) * 16 + z + d / 3 % 3 - 1) * 16 + x + d % 3 - 1;
            for (int d = 0; d < 27; d++) if (d / 9 == 1 || (y + d / 9 - 1 is >= 0 and <= 7)) rw[I(d)].EnterReadLock(); w.Copiar(m, x, y, z); for (int d = 0; d < 27; d++) if (d / 9 == 1 || (y + d / 9 - 1 is >= 0 and <= 7)) rw[I(d)].ExitReadLock(); w.GulosoBinario(Malha.Chave.TipoAOLuz);
        });
    }

    // ---------- 4. Despejo para compressão ----------
    static void Despejar(Mundo m, string dir)
    {
        using var fd = new BinaryWriter(File.Create(Path.Combine(dir, "denso.bin"))); using var fp = new BinaryWriter(File.Create(Path.Combine(dir, "paleta.bin"))); using var f8 = new BinaryWriter(File.Create(Path.Combine(dir, "indice8.bin"))); var d = new ushort[32768]; var idx = new int[32768]; int nn = 0;
        for (int cy = 0; cy < SY / 32; cy++) for (int cz = 0; cz < SZ / 32; cz++) for (int cx = 0; cx < SX / 32; cx++)
        {
            Extrair(m, cx, cy, cz, 5, d); var (p, n) = PaletaUtil.Montar(d, idx); if (n == 1) continue; nn++; fd.Write(65536); fd.Write(MemoryMarshal.AsBytes(d.AsSpan()));
            int b = PaletaUtil.BitsPot(n), s = 6 - System.Numerics.BitOperations.Log2((uint)b), mk = (1 << s) - 1; var w = new ulong[32768 >> s]; for (int i = 0; i < 32768; i++) w[i >> s] |= (ulong)idx[i] << ((i & mk) * b); var pb = MemoryMarshal.AsBytes(p.AsSpan(0, n)); fp.Write(pb.Length + w.Length * 8); fp.Write(pb); fp.Write(MemoryMarshal.AsBytes(w.AsSpan()));
            var i8 = new byte[32768]; for (int i = 0; i < 32768; i++) i8[i] = (byte)idx[i]; f8.Write(pb.Length + 32768); f8.Write(pb); f8.Write(i8);
        }
        Diga($"chunks nao uniformes={nn} de {SX / 32 * (SY / 32) * (SZ / 32)}");
    }

    // ---------- 5. Custo de chamada entre linguagens ----------
    [LibraryImport("kernel32.dll")] private static partial uint GetCurrentThreadId();
    [LibraryImport("kernel32.dll"), SuppressGCTransition] private static partial uint GetCurrentProcessId();
    [MethodImpl(MethodImplOptions.NoInlining)] static uint Gerenciada(uint x) => x + 1;
    static void Ffi()
    {
        const int n = 50_000_000; uint s = 0; Diga("caso;ns_por_chamada (mediana de 7)");
        double Med(Action f) => Melhor(7, f) * 1e6 / n; double vazio = Med(() => { uint q = 0; for (int i = 0; i < n; i++) q = q * 3 + (uint)i; s += q; });
        Diga($"laco_sem_chamada;{F(vazio)}"); Diga($"funcao_gerenciada_nao_inline;{F(Med(() => { uint q = 0; for (int i = 0; i < n; i++) q = Gerenciada(q); s += q; }))}");
        Diga($"nativa_com_transicao_do_GC (GetCurrentThreadId);{F(Med(() => { uint q = 0; for (int i = 0; i < n; i++) q += GetCurrentThreadId(); s += q; }))}"); Diga($"nativa_sem_transicao (GetCurrentProcessId);{F(Med(() => { uint q = 0; for (int i = 0; i < n; i++) q += GetCurrentProcessId(); s += q; }))}");
        Diga("\ncopia;bytes;ns_mediana"); foreach (int kb in new[] { 4, 16, 64, 78, 256 }) { int by = kb == 78 ? 34 * 34 * 34 * 2 : kb * 1024; var o = new byte[by * 512]; var dd = new byte[by]; int rep = 512 * Math.Max(1, 4096 / kb / 16); double t = Melhor(9, () => { for (int i = 0; i < rep; i++) o.AsSpan((i & 511) * by, by).CopyTo(dd); }) * 1e6 / rep; Diga($"origem fria (512 blocos alternados);{by};{F(t, 0)}"); double tq = Melhor(9, () => { for (int i = 0; i < rep; i++) o.AsSpan(0, by).CopyTo(dd); }) * 1e6 / rep; Diga($"origem quente (mesmo bloco);{by};{F(tq, 0)}"); }
        Consumir = (ushort)s;
    }
}
