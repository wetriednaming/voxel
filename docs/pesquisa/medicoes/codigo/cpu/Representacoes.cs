using System.Numerics;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

// Cada representação é uma struct genérica especializada pelo JIT: não há chamada virtual no caminho medido.
interface IRep
{
    void Codificar(ushort[] d, int log);
    ushort Ler(int i);
    void Escrever(int i, ushort v);
    void Desempacotar(ushort[] s);
    long Bytes { get; } // carga útil + 16 bytes de cabeçalho por chunk; ignora o cabeçalho de objetos do .NET
}

struct Denso : IRep
{
    ushort[] d;
    public void Codificar(ushort[] s, int log) => d = (ushort[])s.Clone();
    [MethodImpl(MethodImplOptions.AggressiveInlining)] public ushort Ler(int i) => d[i];
    [MethodImpl(MethodImplOptions.AggressiveInlining)] public void Escrever(int i, ushort v) => d[i] = v;
    public void Desempacotar(ushort[] s) => d.CopyTo(s, 0);
    public long Bytes => d.Length * 2L + 16;
}

static class PaletaUtil
{
    [ThreadStatic] static int[] mapa;
    public static (ushort[] pal, int n) Montar(ushort[] d, int[] idx)
    {
        mapa ??= new int[65536]; var pal = new List<ushort>(); ushort ant = d[0]; mapa[ant] = 1; pal.Add(ant); int ia = 0;
        for (int i = 0; i < d.Length; i++) { ushort v = d[i]; if (v != ant) { ant = v; int m = mapa[v]; if (m == 0) { pal.Add(v); mapa[v] = m = pal.Count; } ia = m - 1; } idx[i] = ia; }
        foreach (var p in pal) mapa[p] = 0; return (pal.ToArray(), pal.Count);
    }
    public static int BitsExatos(int n) => n <= 1 ? 0 : 32 - BitOperations.LeadingZeroCount((uint)(n - 1));
    public static int BitsPot(int n) { int b = BitsExatos(n); return b == 0 ? 0 : (int)BitOperations.RoundUpToPowerOf2((uint)b); }
}

// Paleta com índices de 0, 1, 2, 4, 8 ou 16 bits: um índice nunca cruza a palavra de 64 bits.
struct PaletaPot : IRep
{
    ulong[] w; ushort[] pal; int s, m, b, usados, vol; ulong mask;
    void Definir(int bits) { b = bits; mask = bits == 0 ? 0 : (1UL << bits) - 1; if (bits == 0) { s = 31; m = 0; w = new ulong[1]; } else { int l = 6 - BitOperations.Log2((uint)bits); s = l; m = (1 << l) - 1; w = new ulong[(vol + m) >> l]; } }
    public void Codificar(ushort[] d, int log)
    {
        vol = d.Length; var idx = new int[vol]; var (p, n) = PaletaUtil.Montar(d, idx); Definir(PaletaUtil.BitsPot(n)); pal = new ushort[1 << b]; Array.Copy(p, pal, n); usados = n;
        if (b > 0) for (int i = 0; i < vol; i++) w[i >> s] |= (ulong)idx[i] << ((i & m) * b);
    }
    [MethodImpl(MethodImplOptions.AggressiveInlining)] public ushort Ler(int i) => pal[(int)((w[i >> s] >> ((i & m) * b)) & mask)];
    public void Escrever(int i, ushort v)
    {
        int k = Array.IndexOf(pal, v, 0, usados); if (k < 0) { if (usados == pal.Length) Crescer(); k = usados; pal[usados++] = v; }
        if (b == 0) return; int sh = (i & m) * b; ref ulong x = ref w[i >> s]; x = (x & ~(mask << sh)) | ((ulong)k << sh);
    }
    void Crescer()
    {
        int nb = b == 0 ? 1 : b * 2; var aw = w; int os = s, om = m, ob = b; ulong omask = mask; var np = new ushort[1 << nb]; Array.Copy(pal, np, usados); Definir(nb); pal = np;
        for (int i = 0; i < vol; i++) { ulong k = (aw[i >> os] >> ((i & om) * ob)) & omask; w[i >> s] |= k << ((i & m) * b); }
    }
    public void Desempacotar(ushort[] o)
    {
        if (b == 0) { Array.Fill(o, pal[0]); return; }
        int porPalavra = 64 >> BitOperations.Log2((uint)b), j = 0; ref ushort p = ref MemoryMarshal.GetArrayDataReference(pal); ref ushort r = ref MemoryMarshal.GetArrayDataReference(o);
        foreach (ulong x0 in w) { ulong x = x0; for (int k = 0; k < porPalavra; k++) { Unsafe.Add(ref r, j++) = Unsafe.Add(ref p, (int)(x & mask)); x >>= b; } }
    }
    public long Bytes => (b == 0 ? 0 : w.Length * 8L) + (b == 16 ? usados : pal.Length) * 2L + 16;
}

// Paleta com o número exato de bits: menos memória, mas o índice pode cruzar palavras (leitura não alinhada).
struct PaletaExata : IRep
{
    byte[] w; ushort[] pal; int b, usados, vol; uint mask;
    public void Codificar(ushort[] d, int log)
    {
        vol = d.Length; var idx = new int[vol]; var (p, n) = PaletaUtil.Montar(d, idx); b = PaletaUtil.BitsExatos(n); mask = (1u << b) - 1; pal = new ushort[1 << b]; Array.Copy(p, pal, n); usados = n;
        w = new byte[(vol * b + 7) / 8 + 4]; if (b > 0) for (int i = 0; i < vol; i++) Por(i, (uint)idx[i]);
    }
    [MethodImpl(MethodImplOptions.AggressiveInlining)] void Por(int i, uint k) { int bit = i * b; ref byte r = ref w[bit >> 3]; uint x = Unsafe.ReadUnaligned<uint>(ref r); int sh = bit & 7; Unsafe.WriteUnaligned(ref r, (x & ~(mask << sh)) | (k << sh)); }
    [MethodImpl(MethodImplOptions.AggressiveInlining)] public ushort Ler(int i) { int bit = i * b; return pal[(int)((Unsafe.ReadUnaligned<uint>(ref w[bit >> 3]) >> (bit & 7)) & mask)]; }
    public void Escrever(int i, ushort v)
    {
        int k = Array.IndexOf(pal, v, 0, usados);
        if (k < 0) { if (usados == pal.Length) { var t = new ushort[vol]; Desempacotar(t); var np = new ushort[pal.Length * 2]; Array.Copy(pal, np, usados); var a = this; b++; mask = (1u << b) - 1; w = new byte[(vol * b + 7) / 8 + 4]; for (int j = 0; j < vol; j++) { int bit = j * a.b; Por(j, (Unsafe.ReadUnaligned<uint>(ref a.w[bit >> 3]) >> (bit & 7)) & a.mask); } pal = np; } k = usados; pal[usados++] = v; }
        if (b > 0) Por(i, (uint)k);
    }
    public void Desempacotar(ushort[] o) { for (int i = 0; i < o.Length; i++) o[i] = Ler(i); }
    public long Bytes => (b == 0 ? 0 : w.Length) + (b == 16 ? usados : pal.Length) * 2L + 16;
}

// RLE por coluna vertical: tabela de início por coluna + trechos (bloco, y final).
struct RleColuna : IRep
{
    ushort[] ini; uint[] tr; int log, n;
    public void Codificar(ushort[] d, int lg)
    {
        log = lg; n = 1 << lg; ini = new ushort[n * n + 1]; var l = new List<uint>();
        for (int c = 0; c < n * n; c++) { ini[c] = checked((ushort)l.Count); ushort a = d[c]; for (int y = 1; y < n; y++) { ushort v = d[(y << (2 * lg)) + c]; if (v != a) { l.Add((uint)a << 16 | (uint)y); a = v; } } l.Add((uint)a << 16 | (uint)n); }
        ini[n * n] = checked((ushort)l.Count); tr = l.ToArray();
    }
    [MethodImpl(MethodImplOptions.AggressiveInlining)] public ushort Ler(int i) { int y = i >> (2 * log), k = ini[i & (n * n - 1)]; while ((tr[k] & 0xFFFF) <= (uint)y) k++; return (ushort)(tr[k] >> 16); }
    public void Escrever(int i, ushort v)
    {
        int y = i >> (2 * log), c = i & (n * n - 1); Span<ushort> col = stackalloc ushort[n]; int k = ini[c], f = ini[c + 1], yy = 0; for (int j = k; j < f; j++) { int e = (int)(tr[j] & 0xFFFF); while (yy < e) col[yy++] = (ushort)(tr[j] >> 16); }
        if (col[y] == v) return; col[y] = v; Span<uint> nv = stackalloc uint[n]; int q = 0; ushort a = col[0]; for (int t = 1; t < n; t++) if (col[t] != a) { nv[q++] = (uint)a << 16 | (uint)t; a = col[t]; } nv[q++] = (uint)a << 16 | (uint)n;
        int dif = q - (f - k); if (dif != 0) { var nt = new uint[tr.Length + dif]; Array.Copy(tr, 0, nt, 0, k); Array.Copy(tr, f, nt, k + q, tr.Length - f); tr = nt; for (int t = c + 1; t < ini.Length; t++) ini[t] = checked((ushort)(ini[t] + dif)); }
        nv[..q].CopyTo(tr.AsSpan(k));
    }
    public void Desempacotar(ushort[] o) { for (int c = 0; c < n * n; c++) { int y = 0; for (int k = ini[c]; k < ini[c + 1]; k++) { int e = (int)(tr[k] & 0xFFFF); ushort v = (ushort)(tr[k] >> 16); while (y < e) { o[(y << (2 * log)) + c] = v; y++; } } } }
    public long Bytes => ini.Length * 2L + tr.Length * 4L + 16;
}

// Octree por ponteiros: grupos de 8 filhos de 32 bits; valor negativo = folha uniforme.
struct Octree : IRep
{
    int[] g; int usados, raiz, log;
    static int Morton(int x, int y, int z, int nivel) => ((x >> nivel) & 1) | ((z >> nivel) & 1) << 1 | ((y >> nivel) & 1) << 2;
    public void Codificar(ushort[] d, int lg) { log = lg; var l = new List<int>(); int n = 1 << lg; raiz = No(d, l, 0, 0, 0, lg, n); g = l.ToArray(); usados = g.Length; }
    static int No(ushort[] d, List<int> l, int x, int y, int z, int nivel, int n)
    {
        if (nivel == 0) return ~d[(y * n + z) * n + x]; int h = 1 << (nivel - 1); Span<int> f = stackalloc int[8]; bool igual = true;
        for (int k = 0; k < 8; k++) { f[k] = No(d, l, x + (k & 1) * h, y + (k >> 2) * h, z + (k >> 1 & 1) * h, nivel - 1, n); if (f[k] >= 0 || f[k] != f[0]) igual = false; }
        if (igual) return f[0]; int b = l.Count; for (int k = 0; k < 8; k++) l.Add(f[k]); return b;
    }
    [MethodImpl(MethodImplOptions.AggressiveInlining)] public ushort Ler(int i)
    {
        int m = (1 << log) - 1, x = i & m, z = (i >> log) & m, y = i >> (2 * log), no = raiz, nv = log - 1; while (no >= 0) no = g[no + Morton(x, y, z, nv--)]; return (ushort)~no;
    }
    public void Escrever(int i, ushort v)
    {
        int m = (1 << log) - 1, x = i & m, z = (i >> log) & m, y = i >> (2 * log); if (Ler(i) == v) return; int pai = -1, no = raiz;
        for (int nv = log - 1; nv >= 0; nv--)
        {
            if (no < 0) { if (usados + 8 > g.Length) Array.Resize(ref g, Math.Max(64, g.Length + g.Length / 2 & ~7)); int novo = usados; for (int k = 0; k < 8; k++) g[usados++] = no; if (pai < 0) raiz = novo; else g[pai] = novo; no = novo; }
            pai = no + Morton(x, y, z, nv); no = g[pai];
        }
        g[pai] = ~v;
    }
    public void Desempacotar(ushort[] o) => Encher(o, raiz, 0, 0, 0, log);
    void Encher(ushort[] o, int no, int x, int y, int z, int nv)
    {
        if (no < 0) { ushort v = (ushort)~no; int t = 1 << nv; for (int a = 0; a < t; a++) for (int c = 0; c < t; c++) o.AsSpan((((y + a) << log) + z + c << log) + x, t).Fill(v); return; }
        int h = 1 << (nv - 1); for (int k = 0; k < 8; k++) Encher(o, g[no + k], x + (k & 1) * h, y + (k >> 2) * h, z + (k >> 1 & 1) * h, nv - 1);
    }
    public long Bytes => usados * 4L + 16;
}
