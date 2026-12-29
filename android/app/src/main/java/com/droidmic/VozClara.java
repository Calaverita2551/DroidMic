package com.droidmic;

/**
 * Limpia y refuerza la voz en el teléfono, sin internet:
 * quita graves (golpes, zumbido), reduce el ruido constante,
 * sube el volumen y evita que sature.
 */
public final class VozClara {
    private static final float TARGET = 0.22f;   // volumen al que se lleva la voz
    private static final float MIN_BOOST = 3f;   // como mínimo, el triple
    private static final float MAX_BOOST = 16f;
    private static final float QUIET = 0.0015f;  // debajo de esto no cambia nada

    private final float b0, b1, b2, a1, a2;      // filtro pasa altos (90 Hz)
    private final float attack, release;
    private float x1, x2, y1, y2;
    private float reference = 0.03f;             // qué tan fuerte viene la voz
    private float gain = MIN_BOOST;
    private final Denoiser denoiser;

    public VozClara(int rate) {
        denoiser = new Denoiser(rate);
        double w = 2 * Math.PI * 90 / rate;
        double cos = Math.cos(w);
        double alpha = Math.sin(w) / (2 * 0.707);
        double a0 = 1 + alpha;
        b0 = (float) ((1 + cos) / 2 / a0);
        b1 = (float) (-(1 + cos) / a0);
        b2 = b0;
        a1 = (float) (-2 * cos / a0);
        a2 = (float) ((1 - alpha) / a0);
        attack = (float) (1 - Math.exp(-1.0 / (0.004 * rate)));
        release = (float) (1 - Math.exp(-1.0 / (0.09 * rate)));
    }

    /** Procesa un bloque de unos 20 ms en el mismo arreglo. userGain: 1 = 100 %. */
    public void process(short[] samples, int count, float userGain) {
        if (count <= 0) return;
        float[] clean = new float[count];
        for (int i = 0; i < count; i++) {
            float x = samples[i] / 32768f;
            float y = b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2;
            x2 = x1; x1 = x; y2 = y1; y1 = y;
            clean[i] = y;
        }
        denoiser.process(clean, count);
        double sum = 0;
        for (float y : clean) sum += y * y;
        float level = (float) Math.sqrt(sum / count);

        // Siempre amplifica: no hay que "detectar" la voz para subirla.
        // La referencia sube al instante con sonidos fuertes y baja despacio;
        // en silencio casi total se queda donde estaba.
        if (level > reference) reference += (level - reference) * 0.5f;
        else if (level > QUIET) reference += (level - reference) * 0.01f;
        float boost = Math.max(MIN_BOOST, Math.min(MAX_BOOST, TARGET / reference));
        // Lo que es muchísimo más bajo que tu voz (menos del 15 %) se atenúa un poco.
        float near = Math.max(0f, Math.min(1f, (level / reference - 0.05f) / 0.1f));
        boost *= 0.35f + 0.65f * near;

        for (int i = 0; i < count; i++) {
            gain += (boost - gain) * (boost < gain ? attack : release);
            float out = clean[i] * gain * userGain;
            // Limitador suave: redondea los picos en vez de recortarlos.
            float size = Math.abs(out);
            if (size > 0.7f) {
                out = Math.signum(out) * (0.7f + 0.3f * (float) Math.tanh((size - 0.7f) / 0.3f));
            }
            samples[i] = (short) Math.round(out * 32767f);
        }
    }
}
