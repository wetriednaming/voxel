// Mundo sintético e determinístico para as medições. Código descartável: não é base para o jogo.
using System.Numerics;
using System.Runtime.CompilerServices;

static class Ruido
{
    [MethodImpl(MethodImplOptions.AggressiveInlining)]
    public static uint Hash(int x, int y, int z, uint s)
    {
        uint h = s ^ 0x9E3779B9u;
        h = (h ^ (uint)x) * 0x85EBCA6Bu; h ^= h >> 13;
        h = (h ^ (uint)y) * 0xC2B2AE35u; h ^= h >> 16;
        h = (h ^ (uint)z) * 0x27D4EB2Fu; h ^= h >> 15;
        return h * 0x165667B1u ^ (h >> 14);
    }
    static float Grad3(uint h, float x, float y, float z)
    {
        h &= 15; float u = h < 8 ? x : y, v = h < 4 ? y : (h == 12 || h == 14 ? x : z);
        return ((h & 1) == 0 ? u : -u) + ((h & 2) == 0 ? v : -v);
    }
    static float Fade(float t) => t * t * t * (t * (t * 6 - 15) + 10);
    static float Mix(float a, float b, float t) => a + (b - a) * t;
    public static float Perlin3(float x, float y, float z, uint s)
    {
        int xi = (int)MathF.Floor(x), yi = (int)MathF.Floor(y), zi = (int)MathF.Floor(z);
        x -= xi; y -= yi; z -= zi; float u = Fade(x), v = Fade(y), w = Fade(z);
        float G(int dx, int dy, int dz) => Grad3(Hash(xi + dx, yi + dy, zi + dz, s), x - dx, y - dy, z - dz);
        return Mix(Mix(Mix(G(0,0,0), G(1,0,0), u), Mix(G(0,1,0), G(1,1,0), u), v),
                   Mix(Mix(G(0,0,1), G(1,0,1), u), Mix(G(0,1,1), G(1,1,1), u), v), w);
    }
    public static float Fbm2(float x, float z, int oit, uint s)
    {
        float a = 1, soma = 0, n = 0;
        for (int i = 0; i < oit; i++) { soma += a * Perlin3(x, 0.37f + i, z, s + (uint)i); n += a; a *= 0.5f; x *= 2; z *= 2; }
        return soma / n;
    }
}

static class B
{
    public const ushort Ar = 0, Pedra = 1, Terra = 2, Grama = 3, Areia = 4, Agua = 5, Tronco = 6, Folha = 7,
        Granito = 16, Diorito = 17, Andesito = 18, Cascalho = 19, Base = 20, Ardosia = 21, Capim = 24, Tocha = 25;
    // Folhas contam como opacas (modo "rápido"); água, capim e tocha não entram na malha opaca.
    [MethodImpl(MethodImplOptions.AggressiveInlining)]
    public static bool Opaco(ushort b) => b != Ar && b != Agua && b != Capim && b != Tocha;
}

sealed class Mundo
{
    public const int Mar = 80; public static ParallelOptions Paralelo = new(); // o modo "geracao" limita as threads por aqui
    public readonly int SX, SY, SZ, OX, OZ; public readonly ushort[] Blocos; public byte[] Luz; public readonly uint Semente;
    public Mundo(int sx, int sy, int sz, uint semente, int ox = 0, int oz = 0)
    { SX = sx; SY = sy; SZ = sz; OX = ox; OZ = oz; Semente = semente; Blocos = new ushort[(long)sx * sy * sz]; }
    [MethodImpl(MethodImplOptions.AggressiveInlining)] public int I(int x, int y, int z) => (y * SZ + z) * SX + x;
    bool Dentro(int x, int y, int z) => (uint)x < (uint)SX && (uint)y < (uint)SY && (uint)z < (uint)SZ;

    static int Altura(int x, int z, uint s)
    {
        float c = Ruido.Fbm2(x / 420f, z / 420f, 3, s), m = Ruido.Fbm2(x / 130f, z / 130f, 4, s + 77);
        return (int)(88 + c * 95 + m * 34 * (0.4f + MathF.Max(0, c + 0.3f)));
    }

    public void Gerar()
    {
        uint s = Semente; var alt = new int[SX * SZ];
        Parallel.For(0, SZ, Paralelo, z => { for (int x = 0; x < SX; x++) alt[z * SX + x] = Math.Clamp(Altura(x + OX, z + OZ, s), 4, SY - 12); });
        // Cavernas: dois campos 3D amostrados em grade 4x4x4 e interpolados.
        int gx = SX / 4 + 1, gy = SY / 4 + 1, gz = SZ / 4 + 1; var ca = new float[gx * gy * gz]; var cb = new float[gx * gy * gz]; var cc = new float[gx * gy * gz];
        Parallel.For(0, gy, Paralelo, y => { for (int z = 0; z < gz; z++) for (int x = 0; x < gx; x++) {
            float fx = (x * 4 + OX), fy = y * 4, fz = (z * 4 + OZ); int i = (y * gz + z) * gx + x;
            ca[i] = Ruido.Perlin3(fx / 58, fy / 38, fz / 58, s + 11) + 0.35f * Ruido.Perlin3(fx / 23, fy / 17, fz / 23, s + 12);
            cb[i] = Ruido.Perlin3(fx / 58, fy / 38, fz / 58, s + 21) + 0.35f * Ruido.Perlin3(fx / 23, fy / 17, fz / 23, s + 22);
            cc[i] = Ruido.Perlin3(fx / 95, fy / 55, fz / 95, s + 31); } });
        Parallel.For(0, SY, Paralelo, y => {
            for (int z = 0; z < SZ; z++) for (int x = 0; x < SX; x++) {
                int h = alt[z * SX + x]; ushort b;
                if (y == 0) b = B.Base;
                else if (y > h) b = y <= Mar ? B.Agua : B.Ar;
                else {
                    b = y == h ? (h <= Mar + 1 ? B.Areia : B.Grama) : y > h - 4 ? (h <= Mar + 1 ? B.Areia : B.Terra) : y < 40 ? B.Ardosia : B.Pedra;
                    if (y < h - (h <= Mar + 2 ? 6 : 0) && y > 3) {
                        float A(float[] c) {
                            int X = x >> 2, Y = y >> 2, Z = z >> 2; float u = (x & 3) * .25f, v = (y & 3) * .25f, w = (z & 3) * .25f;
                            int i = (Y * gz + Z) * gx + X, dy = gz * gx, dz = gx; float L(float a, float d, float t) => a + (d - a) * t;
                            return L(L(L(c[i], c[i + 1], u), L(c[i + dz], c[i + dz + 1], u), w), L(L(c[i + dy], c[i + dy + 1], u), L(c[i + dy + dz], c[i + dy + dz + 1], u), w), v);
                        }
                        float p = A(ca), q = A(cb);
                        if (p * p + q * q < 0.016f || (y < h - 14 && A(cc) > 0.46f)) b = B.Ar;
                    }
                }
                Blocos[I(x, y, z)] = b;
            }
        });
        Veios(s); Superficie(alt, s);
    }

    void Veios(uint s)
    {
        // Bolsões por célula de 16³: variantes de pedra (raio maior) e 8 minérios (raio menor).
        int cx = SX / 16, cy = SY / 16, cz = SZ / 16;
        for (int c = 0; c < cy; c++) for (int k = 0; k < cz; k++) for (int j = 0; j < cx; j++) {
            for (int n = 0; n < 7; n++) {
                uint h = Ruido.Hash(j + OX / 16, c, k + OZ / 16, s + 500 + (uint)n); if ((h & 7) > (n < 2 ? 2 : 4)) continue;
                ushort b = n < 2 ? (ushort)(B.Granito + (h >> 3) % 4) : (ushort)(8 + (h >> 3) % 8);
                float r = n < 2 ? 3.2f + (h >> 8 & 3) : 1.2f + (h >> 8 & 3) * 0.35f;
                int x0 = j * 16 + (int)(h >> 12 & 15), y0 = c * 16 + (int)(h >> 16 & 15), z0 = k * 16 + (int)(h >> 20 & 15), ri = (int)r + 1;
                for (int y = y0 - ri; y <= y0 + ri; y++) for (int z = z0 - ri; z <= z0 + ri; z++) for (int x = x0 - ri; x <= x0 + ri; x++) {
                    if (!Dentro(x, y, z)) continue; float dx = x - x0, dy = y - y0, dz = z - z0; if (dx * dx + dy * dy + dz * dz > r * r) continue;
                    int i = I(x, y, z); if (Blocos[i] == B.Pedra || Blocos[i] == B.Ardosia) Blocos[i] = b;
                }
            }
        }
    }

    void Superficie(int[] alt, uint s)
    {
        for (int z = 0; z < SZ; z++) for (int x = 0; x < SX; x++) {
            int h = alt[z * SX + x]; if (Blocos[I(x, h, z)] != B.Grama) continue; uint r = Ruido.Hash(x + OX, 9, z + OZ, s + 900);
            if (r % 150 == 0 && x > 3 && z > 3 && x < SX - 4 && z < SZ - 4 && h < SY - 12) {
                int t = 4 + (int)(r >> 10) % 3;
                for (int y = h + t - 2; y <= h + t + 1; y++) { int R = y >= h + t ? 1 : 2; for (int dz = -R; dz <= R; dz++) for (int dx = -R; dx <= R; dx++) { int i = I(x + dx, y, z + dz); if (Blocos[i] == B.Ar || Blocos[i] == B.Capim) Blocos[i] = B.Folha; } }
                for (int y = h + 1; y <= h + t; y++) Blocos[I(x, y, z)] = B.Tronco;
            } else if (r % 5 == 1 && Blocos[I(x, h + 1, z)] == B.Ar) Blocos[I(x, h + 1, z)] = B.Capim;
        }
        // Tochas espalhadas no chão das cavernas, para haver luz artificial.
        for (int y = 5; y < 70; y++) for (int z = 1; z < SZ - 1; z++) for (int x = 1; x < SX - 1; x++) {
            int i = I(x, y, z); if (Blocos[i] == B.Ar && B.Opaco(Blocos[i - SX * SZ]) && Ruido.Hash(x + OX, y, z + OZ, s + 1234) % 160 == 0) Blocos[i] = B.Tocha;
        }
    }

    // Luz do céu (4 bits altos) e de blocos (4 bits baixos), por busca em largura.
    public void Iluminar()
    {
        Luz = new byte[Blocos.Length]; int[] d = { 1, -1, SX, -SX, SX * SZ, -SX * SZ };
        var ceu = new byte[Blocos.Length]; var blk = new byte[Blocos.Length]; var fila = new Queue<int>(1 << 20);
        for (int z = 0; z < SZ; z++) for (int x = 0; x < SX; x++) for (int y = SY - 1; y >= 0; y--) { int i = I(x, y, z); if (Blocos[i] != B.Ar && Blocos[i] != B.Capim) break; ceu[i] = 15; }
        for (int y = 1; y < SY - 1; y++) for (int z = 1; z < SZ - 1; z++) for (int x = 1; x < SX - 1; x++) { int i = I(x, y, z); if (ceu[i] != 15) continue; foreach (int k in d) if (ceu[i + k] == 0 && Passa(Blocos[i + k]) > 0) { fila.Enqueue(i); break; } }
        Espalhar(ceu, fila, d);
        for (int i = 0; i < Blocos.Length; i++) if (Blocos[i] == B.Tocha) { blk[i] = 14; fila.Enqueue(i); }
        Espalhar(blk, fila, d);
        for (int i = 0; i < Luz.Length; i++) Luz[i] = (byte)(ceu[i] << 4 | blk[i]);
    }
    static int Passa(ushort b) => b == B.Agua ? 3 : b == B.Folha ? 2 : B.Opaco(b) ? 0 : 1; // 0 = não passa; n = custo
    void Espalhar(byte[] L, Queue<int> f, int[] d)
    {
        int plano = SX * SZ;
        while (f.Count > 0) { int i = f.Dequeue(); int l = L[i]; if (l <= 1) continue; int y = i / plano, r = i - y * plano, z = r / SX, x = r - z * SX;
            if (x == 0 || z == 0 || y == 0 || x == SX - 1 || z == SZ - 1 || y == SY - 1) continue;
            foreach (int k in d) { int c = Passa(Blocos[i + k]); if (c == 0) continue; int n = l - c; if (n > L[i + k]) { L[i + k] = (byte)n; f.Enqueue(i + k); } } }
    }
}

static class Est
{
    public static double Mediana(List<double> v) { var a = v.ToArray(); Array.Sort(a); return a.Length % 2 == 1 ? a[a.Length / 2] : (a[a.Length / 2 - 1] + a[a.Length / 2]) / 2; }
    public static double P(double[] ordenado, double p) => ordenado[Math.Clamp((int)Math.Ceiling(p * ordenado.Length) - 1, 0, ordenado.Length - 1)];
    public static string N(double v, int c = 2) => v.ToString("F" + c, System.Globalization.CultureInfo.InvariantCulture);
}
