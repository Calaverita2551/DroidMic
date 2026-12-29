package com.droidmic;

/**
 * Quita el ruido constante (ventilador, aire, siseo) también mientras hablas:
 * separa el sonido en frecuencias y baja las que casi solo tienen ruido.
 * Añade entre 20 y 30 ms de retraso.
 */
final class Denoiser {
    private static final float FLOOR = 0.22f;        // lo más que baja una frecuencia: -13 dB
    private static final int WINDOWS = 6;

    private final int size, hop;
    private final float[] window, re, im, input, overlap, output, smooth, noise, previous;
    private final float[][] minimums;
    private int fill, read, slot, frames;

    Denoiser(int rate) {
        size = rate > 24000 ? 1024 : 512;            // unos 21-32 ms
        hop = size / 4;
        window = new float[size];
        for (int i = 0; i < size; i++) {
            window[i] = (float) Math.sqrt(0.5 - 0.5 * Math.cos(2 * Math.PI * i / size));
        }
        re = new float[size];
        im = new float[size];
        input = new float[size];
        overlap = new float[size];
        output = new float[hop];
        smooth = new float[size / 2 + 1];
        noise = new float[size / 2 + 1];
        previous = new float[size / 2 + 1];
        minimums = new float[WINDOWS][size / 2 + 1];
        for (float[] m : minimums) java.util.Arrays.fill(m, Float.MAX_VALUE);
    }

    /** Limpia el arreglo en su lugar; la salida va retrasada una ventana. */
    void process(float[] samples, int count) {
        for (int i = 0; i < count; i++) {
            input[size - hop + fill] = samples[i];
            samples[i] = output[read];
            fill++;
            read++;
            if (fill == hop) {
                frame();
                fill = 0;
                read = 0;
            }
        }
    }

    private void frame() {
        for (int i = 0; i < size; i++) {
            re[i] = input[i] * window[i];
            im[i] = 0;
        }
        fft(re, im, false);
        // Cada medio segundo (aprox.) empieza una ventana nueva de mínimos.
        int perWindow = 90;
        if (++frames > perWindow) {
            frames = 1;
            slot = (slot + 1) % WINDOWS;
            java.util.Arrays.fill(minimums[slot], Float.MAX_VALUE);
        }
        for (int k = 0; k <= size / 2; k++) {
            float power = re[k] * re[k] + im[k] * im[k];
            smooth[k] = smooth[k] == 0 ? power : 0.85f * smooth[k] + 0.15f * power;
            minimums[slot][k] = Math.min(minimums[slot][k], smooth[k]);
            float low = Float.MAX_VALUE;
            for (float[] m : minimums) low = Math.min(low, m[k]);
            noise[k] = Math.max(1e-9f, low * 1.3f);  // el mínimo se queda corto
            float snr = power / noise[k];
            // Se suaviza con el cuadro anterior para que no "burbujee".
            float prior = 0.96f * previous[k] / noise[k] + 0.04f * Math.max(snr - 1, 0);
            float gain = Math.max(FLOOR, prior / (1 + prior));
            previous[k] = gain * gain * power;
            re[k] *= gain;
            im[k] *= gain;
            if (k > 0 && k < size / 2) {
                re[size - k] = re[k];
                im[size - k] = -im[k];
            }
        }
        fft(re, im, true);
        // Con ventanas raíz de Hann y salto de 1/4, la suma da 2.
        for (int i = 0; i < size; i++) overlap[i] += re[i] * window[i] * 0.5f;
        System.arraycopy(overlap, 0, output, 0, hop);
        System.arraycopy(overlap, hop, overlap, 0, size - hop);
        java.util.Arrays.fill(overlap, size - hop, size, 0);
        System.arraycopy(input, hop, input, 0, size - hop);
    }

    private static void fft(float[] re, float[] im, boolean inverse) {
        int n = re.length;
        for (int i = 1, j = 0; i < n; i++) {
            int bit = n >> 1;
            for (; (j & bit) != 0; bit >>= 1) j ^= bit;
            j |= bit;
            if (i < j) {
                float t = re[i]; re[i] = re[j]; re[j] = t;
                t = im[i]; im[i] = im[j]; im[j] = t;
            }
        }
        for (int len = 2; len <= n; len <<= 1) {
            double angle = 2 * Math.PI / len * (inverse ? 1 : -1);
            float stepRe = (float) Math.cos(angle), stepIm = (float) Math.sin(angle);
            for (int i = 0; i < n; i += len) {
                float wr = 1, wi = 0;
                for (int k = 0; k < len / 2; k++) {
                    int a = i + k, b = a + len / 2;
                    float r = re[b] * wr - im[b] * wi;
                    float m = re[b] * wi + im[b] * wr;
                    re[b] = re[a] - r; im[b] = im[a] - m;
                    re[a] += r; im[a] += m;
                    float next = wr * stepRe - wi * stepIm;
                    wi = wr * stepIm + wi * stepRe;
                    wr = next;
                }
            }
        }
        if (inverse) {
            for (int i = 0; i < n; i++) { re[i] /= n; im[i] /= n; }
        }
    }
}
