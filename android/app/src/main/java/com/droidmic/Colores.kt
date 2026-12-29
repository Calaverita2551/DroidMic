package com.droidmic

import android.content.Context
import android.content.res.Configuration
import android.graphics.Color

/** Un solo verde para toda la app, en dos tonos. Si quieres otro, se cambia aquí. */
object Colores {
    /** Superficies rellenas con texto blanco: botones, interruptores, selector. */
    val verde get() = tema(Color.rgb(28, 122, 80), Color.rgb(52, 199, 89)) // claro: verde de Apple
    /** El mismo verde más claro, para detalles finos sobre fondo oscuro. */
    val verdeClaro get() = tema(Color.rgb(61, 184, 126), Color.rgb(52, 199, 89))

    // Tema elegido en Configuración; se lee antes de construir la pantalla.
    var claro = false
        private set

    const val SISTEMA = 0
    const val OSCURO = 1
    const val CLARO = 2

    /** Opción elegida: seguir al teléfono, oscuro o claro. */
    fun opcion(context: Context): Int {
        val prefs = context.getSharedPreferences("droidmic_settings", Context.MODE_PRIVATE)
        if (prefs.contains("theme")) return prefs.getInt("theme", SISTEMA)
        // Quien ya había elegido un tema en una versión anterior lo conserva.
        if (!prefs.contains("light_theme")) return SISTEMA
        return if (prefs.getBoolean("light_theme", false)) CLARO else OSCURO
    }

    /** Si la opción se ve clara ahora mismo en este teléfono. */
    fun esClaro(context: Context, opcion: Int): Boolean = when (opcion) {
        CLARO -> true
        OSCURO -> false
        else -> context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK !=
            Configuration.UI_MODE_NIGHT_YES
    }

    fun cargar(context: Context) {
        val opcion = opcion(context)
        claro = esClaro(context, opcion)
        // "light_theme" es el resultado; lo usan la notificación y el icono.
        context.getSharedPreferences("droidmic_settings", Context.MODE_PRIVATE).edit()
            .putInt("theme", opcion).putBoolean("light_theme", claro).apply()
    }

    private fun tema(oscuro: Int, luz: Int) = if (claro) luz else oscuro
    val fondo get() = tema(Color.rgb(15, 18, 22), Color.rgb(242, 242, 247))
    val tarjeta get() = tema(Color.rgb(26, 31, 37), Color.rgb(255, 255, 255))
    val campo get() = tema(Color.rgb(37, 44, 52), Color.rgb(234, 236, 241))
    val texto get() = tema(Color.WHITE, Color.rgb(22, 26, 31))
    val suave get() = tema(Color.rgb(151, 162, 174), Color.rgb(100, 109, 120))
    val borde get() = tema(Color.rgb(52, 61, 70), Color.rgb(214, 218, 225))
    val apagado get() = tema(Color.rgb(78, 88, 99), Color.rgb(198, 202, 209))
}
