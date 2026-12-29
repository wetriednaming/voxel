using System.Numerics;
using System.Runtime.CompilerServices;

// Meshers de chunks de 32³ com borda de 1 bloco (34³). Toda face sai como um inteiro de 64 bits.
sealed class Malha
{
    public const int N = 32, P = 34, P2 = P * P;
    public readonly ushort[] b = new ushort[P * P2]; public readonly byte[] l = new byte[P * P2]; readonly byte[] op = new byte[P * P2];
    public ulong[] Saida = new ulong[32 * 32 * 33 * 3 * 2]; public int Qtd;
    readonly ulong[] colY = new ulong[P2], colZ = new ulong[P2], colX = new ulong[P2];
    readonly ulong[] chave = new ulong[N * N]; readonly uint[] visiveis = new uint[N];
    // direção d: 0=+x 1=-x 2=+y 3=-y 4=+z 5=-z ; (u,v) = eixos do plano
    static readonly int[] Passo = { 1, -1, P2, -P2, P, -P }, PU = { P, P, 1, 1, 1, 1 }, PV = { P2, P2, P, P, P2, P2 };
    public enum Chave { Tipo, TipoAO, TipoAOLuz, TipoAOLuzSuave }

    public void Copiar(Mundo m, int cx, int cy, int cz)
    {
        int x0 = cx * N - 1, y0 = cy * N - 1, z0 = cz * N - 1;
        for (int y = 0; y < P; y++) for (int z = 0; z < P; z++)
        {
            int wy = y0 + y, wz = z0 + z, k = (y * P + z) * P; var db = b.AsSpan(k, P); var dl = l.AsSpan(k, P);
            if (wy >= m.SY) { db.Fill(B.Ar); dl.Fill(0xF0); continue; }
            if (wy < 0 || wz < 0 || wz >= m.SZ) { db.Fill(B.Pedra); dl.Clear(); continue; }
            int a = Math.Max(0, -x0), e = Math.Min(P, m.SX - x0), o = m.I(x0 + a, wy, wz); if (a > 0) { db[0] = B.Pedra; dl[0] = 0; } if (e < P) { db[P - 1] = B.Pedra; dl[P - 1] = 0; }
            m.Blocos.AsSpan(o, e - a).CopyTo(db[a..]); m.Luz.AsSpan(o, e - a).CopyTo(dl[a..]);
        }
    }
    void Opacidade() { for (int i = 0; i < b.Length; i++) op[i] = B.Opaco(b[i]) ? (byte)1 : (byte)0; }
    void Mascaras()
    {
        Array.Clear(colX); Array.Clear(colY); Array.Clear(colZ);
        for (int y = 0, i = 0; y < P; y++) for (int z = 0; z < P; z++) { ulong linha = 0; for (int x = 0; x < P; x++, i++) { ulong o = op[i]; linha |= o << x; colY[z * P + x] |= o << y; colZ[y * P + x] |= o << z; } colX[y * P + z] = linha; }
    }
    [MethodImpl(MethodImplOptions.AggressiveInlining)] int Ao(int s1, int s2, int c) => (op[s1] & op[s2]) != 0 ? 0 : 3 - (op[s1] + op[s2] + op[c]);
    [MethodImpl(MethodImplOptions.AggressiveInlining)] uint LuzVert(int f, int a, int c)
    {   // média da luz do céu e da luz de blocos nas até 4 células que tocam o vértice
        uint ceu = 0, blk = 0, n = 0; void S(int i) { ceu += (uint)l[i] >> 4; blk += (uint)l[i] & 15; n++; }
        S(f); if (op[f + a] == 0) S(f + a); if (op[f + c] == 0) S(f + c); if (op[f + a + c] == 0 && (op[f + a] & op[f + c]) == 0) S(f + a + c); return ceu / n << 4 | blk / n;
    }
    [MethodImpl(MethodImplOptions.AggressiveInlining)]
    ulong Montar(int i, int d, Chave k)
    {
        ulong r = b[i]; if (k == Chave.Tipo) return r | 1UL << 63; int f = i + Passo[d], u = PU[d], v = PV[d];
        int ao = Ao(f - u, f - v, f - u - v) | Ao(f + u, f - v, f + u - v) << 2 | Ao(f - u, f + v, f - u + v) << 4 | Ao(f + u, f + v, f + u + v) << 6; r |= (ulong)ao << 10;
        if (k == Chave.TipoAOLuz) r |= (ulong)l[f] << 18;
        else if (k == Chave.TipoAOLuzSuave) r |= (ulong)(LuzVert(f, -u, -v) | LuzVert(f, u, -v) << 8 | LuzVert(f, -u, v) << 16 | LuzVert(f, u, v) << 24) << 18;
        return r | 1UL << 63;
    }
    [MethodImpl(MethodImplOptions.AggressiveInlining)] void Emitir(int x, int y, int z, int w, int h, int d, ulong k) => Saida[Qtd++] = (ulong)(uint)(x | y << 5 | z << 10 | (w - 1) << 15 | (h - 1) << 20 | d << 25) | k << 32;

    public void Ingenuo(Chave k)
    {
        Qtd = 0; Opacidade();
        for (int y = 1; y <= N; y++) for (int z = 1; z <= N; z++) for (int x = 1; x <= N; x++) { int i = (y * P + z) * P + x; if (op[i] == 0) continue; for (int d = 0; d < 6; d++) if (op[i + Passo[d]] == 0) Emitir(x - 1, y - 1, z - 1, 1, 1, d, Montar(i, d, k)); }
    }
    // Para cada direção: linhas de bits ao longo do eixo da face, com (a,c) = coordenadas do plano perpendicular.
    [MethodImpl(MethodImplOptions.AggressiveInlining)] static ulong Faces(ulong c, int d) => ((d & 1) == 0 ? c & ~(c >> 1) : c & ~(c << 1)) >> 1 & 0xFFFFFFFFUL;
    [MethodImpl(MethodImplOptions.AggressiveInlining)] static (int x, int y, int z) Pos(int d, int s, int u, int v) => (d >> 1) switch { 0 => (s, v, u), 1 => (u, s, v), _ => (u, v, s) };
    ulong Coluna(int d, int u, int v) => (d >> 1) switch { 0 => colX[(v + 1) * P + u + 1], 1 => colY[(v + 1) * P + u + 1], _ => colZ[(v + 1) * P + u + 1] };
    public void Bits(Chave k)
    {
        Qtd = 0; Opacidade(); Mascaras();
        for (int d = 0; d < 6; d++) for (int v = 0; v < N; v++) for (int u = 0; u < N; u++) { ulong f = Faces(Coluna(d, u, v), d); while (f != 0) { int s = BitOperations.TrailingZeroCount(f); f &= f - 1; var (x, y, z) = Pos(d, s, u, v); Emitir(x, y, z, 1, 1, d, Montar(((y + 1) * P + z + 1) * P + x + 1, d, k)); } }
    }
    readonly uint[] fatias = new uint[N * N];
    void Fatiar(int d) { Array.Clear(fatias); for (int v = 0; v < N; v++) for (int u = 0; u < N; u++) { ulong f = Faces(Coluna(d, u, v), d); while (f != 0) { int s = BitOperations.TrailingZeroCount(f); f &= f - 1; fatias[s * N + v] |= 1u << u; } } }
    public void GulosoEscalar(Chave k)
    {
        Qtd = 0; Opacidade(); Mascaras();
        for (int d = 0; d < 6; d++) { Fatiar(d); for (int s = 0; s < N; s++) {
            Array.Clear(chave); uint algum = 0; for (int v = 0; v < N; v++) { uint r = fatias[s * N + v]; algum |= r; while (r != 0) { int u = BitOperations.TrailingZeroCount(r); r &= r - 1; var (x, y, z) = Pos(d, s, u, v); chave[v * N + u] = Montar(((y + 1) * P + z + 1) * P + x + 1, d, k); } }
            if (algum == 0) continue;
            for (int v = 0; v < N; v++) for (int u = 0; u < N;) { ulong c = chave[v * N + u]; if (c == 0) { u++; continue; } int w = 1; while (u + w < N && chave[v * N + u + w] == c) w++; int h = 1; for (; v + h < N; h++) { bool ok = true; for (int q = 0; q < w; q++) if (chave[(v + h) * N + u + q] != c) { ok = false; break; } if (!ok) break; }
                for (int j = 0; j < h; j++) chave.AsSpan((v + j) * N + u, w).Clear(); var (x, y, z) = Pos(d, s, u, v); Emitir(x, y, z, w, h, d, c); u += w; } } }
    }
    readonly ulong[] hk = new ulong[2048]; readonly int[] hv = new int[2048]; uint[] planos = new uint[1024 * N]; readonly ulong[] pk = new ulong[1024]; readonly int[] slot = new int[1024];
    public void GulosoBinario(Chave k)
    {
        Qtd = 0; Opacidade(); Mascaras();
        for (int d = 0; d < 6; d++) { Fatiar(d); for (int s = 0; s < N; s++) {
            int np = 0; ulong ult = 0; int up = -1;
            for (int v = 0; v < N; v++) { uint r = fatias[s * N + v]; while (r != 0) { int u = BitOperations.TrailingZeroCount(r); r &= r - 1; var (x, y, z) = Pos(d, s, u, v); ulong c = Montar(((y + 1) * P + z + 1) * P + x + 1, d, k);
                if (c != ult) { uint q = (uint)((c ^ c >> 29) * 0x9E3779B97F4A7C15UL >> 53); while (hk[q] != 0 && hk[q] != c) q = (q + 1) & 2047; if (hk[q] == 0) { hk[q] = c; hv[q] = np; slot[np] = (int)q; pk[np] = c; Array.Clear(planos, np * N, N); np++; } ult = c; up = hv[q]; }
                planos[up * N + v] |= 1u << u; } }
            for (int p = 0; p < np; p++) { hk[slot[p]] = 0; var pl = planos.AsSpan(p * N, N); for (int v = 0; v < N; v++) { while (pl[v] != 0) { int u = BitOperations.TrailingZeroCount(pl[v]); uint t = pl[v] >> u; int w = t == uint.MaxValue ? 32 : BitOperations.TrailingZeroCount(~t); uint m = (w == 32 ? uint.MaxValue : (1u << w) - 1) << u; int h = 1; while (v + h < N && (pl[v + h] & m) == m) { pl[v + h] &= ~m; h++; } pl[v] &= ~m; var (x, y, z) = Pos(d, s, u, v); Emitir(x, y, z, w, h, d, pk[p]); } } }
        } }
    }
}
