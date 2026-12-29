package com.droidmic

import android.content.Context

/** Idioma de la app. El texto en español es la clave; aquí está su versión en inglés. */
object Idioma {
    var ingles = false
        private set

    fun cargar(context: Context) {
        ingles = context.getSharedPreferences("droidmic_settings", Context.MODE_PRIVATE)
            .getString("lang", "es") == "en"
    }

    fun t(es: String): String {
        if (!ingles) return es
        en[es]?.let { return it }
        if (es.startsWith("Error: ")) return "Error: " + t(es.removePrefix("Error: "))
        return es.replace("Se perdió el micrófono", "Microphone lost")
    }

    private val en = mapOf(
        // Pantalla principal
        "Tu teléfono como micrófono de Windows" to "Your phone as a Windows microphone",
        "ESTADO DE CONEXIÓN" to "CONNECTION STATUS",
        "Audio por Wi-Fi · UDP 50005" to "Audio over Wi-Fi · UDP 50005",
        "TU COMPUTADORA" to "YOUR COMPUTER",
        "Escanear QR" to "Scan QR",
        "NIVEL DE AUDIO" to "AUDIO LEVEL",
        "GANANCIA DEL MICRÓFONO" to "MICROPHONE GAIN",
        "MUTE" to "MUTE",
        "ACTIVAR" to "UNMUTE",
        "Ajusta cuánto se amplifica tu voz. 100% = nivel original." to "Adjusts how much your voice is amplified. 100% = original level.",
        "Teléfono y PC deben estar en la misma red Wi-Fi." to "Phone and PC must be on the same Wi-Fi network.",
        "Conectar micrófono" to "Connect microphone",
        "Desconectar" to "Disconnect",
        // Estados y avisos
        "Desconectado" to "Disconnected",
        "Conectando…" to "Connecting…",
        "Esperando a la PC…" to "Waiting for the PC…",
        "La PC está recibiendo" to "The PC is receiving",
        "La PC no responde" to "The PC is not responding",
        "No se pudo abrir el escáner. Intenta otra vez." to "Could not open the scanner. Try again.",
        "Ese QR no es de DroidMic" to "That QR is not from DroidMic",
        "Falta el permiso del micrófono" to "Microphone permission is missing",
        "No se pudo iniciar el micrófono" to "Could not start the microphone",
        // Emparejamiento y calidad
        "Se conecta escaneando el QR que muestra DroidMic en la PC." to "Connect by scanning the QR shown by DroidMic on the PC.",
        "PC emparejada" to "PC paired",
        "Sin emparejar" to "Not paired",
        "Revisa que la PC esté recibiendo o vuelve a escanear el QR." to "Check that the PC is receiving, or scan the QR again.",
        "Calidad de audio" to "Audio quality",
        "Ligera" to "Light",
        "Alta" to "High",
        "Pura" to "Pure",
        "16 kHz. Voz clara y menos datos, para Wi-Fi débil." to "16 kHz. Clear voice and less data, for weak Wi-Fi.",
        "48 kHz. La recomendada para llamadas y juegos." to "48 kHz. Recommended for calls and games.",
        "48 kHz sin filtros del teléfono. Puede sonar más bajo." to "48 kHz without the phone's filters. May sound quieter.",
        "La calidad cambia la próxima vez que conectes." to "Quality changes the next time you connect.",
        // Voz clara
        "VOZ CLARA" to "CLEAR VOICE",
        "Reducir ruido y reforzar mi voz" to "Reduce noise and boost my voice",
        "Reduce el ruido y sube tu voz sin saturar." to "Reduces noise and raises your voice without clipping.",
        // Espejo de voz
        "ESCUCHARTE EN LA PC" to "HEAR YOURSELF ON THE PC",
        "Oír mi voz en la PC" to "Play my voice on the PC",
        "Suena en los audífonos de la PC mientras estás conectado." to "Plays on the PC's headphones while you are connected.",
        // Diálogos
        "Cancelar" to "Cancel",
        "Acerca de" to "About",
        "El audio va cifrado de tu teléfono a tu PC por tu red Wi-Fi." to "Audio travels encrypted from your phone to your PC over your Wi-Fi.",
        "El escáner de QR es de Google (ML Kit), que puede enviar a Google datos del dispositivo y de uso." to "The QR scanner is Google's (ML Kit), which may send device and usage data to Google.",
        "Efectos de vidrio: AndroidLiquidGlass de Kyant (Apache 2.0)." to "Glass effects: AndroidLiquidGlass by Kyant (Apache 2.0).",
        "En la PC usa VB-CABLE de VB-Audio (donationware): www.vb-cable.com" to "On the PC it uses VB-CABLE by VB-Audio (donationware): www.vb-cable.com",
        "Ver licencias" to "View licenses",
        "Ocultar licencias" to "Hide licenses",
        // Configuración
        "Apariencia" to "Appearance",
        "Sistema" to "System",
        "Oscuro" to "Dark",
        "Claro" to "Light",
        "Configuración" to "Settings",
        "Idioma" to "Language",
        "Sonidos al conectar" to "Connection sounds",
        "Vibrar al tocar botones" to "Vibrate on button taps",
        "Pantalla encendida al transmitir" to "Keep screen on while streaming",
        "Guardar" to "Save",
        // Notificación
        "Micrófono activo" to "Microphone active",
        "DroidMic está usando el micrófono" to "DroidMic is using the microphone",
        "Enviando audio a" to "Sending audio to",
        "Detener" to "Stop"
    )
}
