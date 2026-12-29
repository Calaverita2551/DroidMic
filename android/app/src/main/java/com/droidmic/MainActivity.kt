package com.droidmic

import android.Manifest
import androidx.activity.ComponentActivity
import androidx.activity.ComponentDialog
import android.content.Intent
import android.os.Build
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import com.google.mlkit.vision.barcode.common.Barcode
import com.google.mlkit.vision.codescanner.GmsBarcodeScannerOptions
import com.google.mlkit.vision.codescanner.GmsBarcodeScanning
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.View
import android.view.animation.DecelerateInterpolator
import android.widget.LinearLayout
import android.widget.TextView
import com.droidmic.Idioma.t

class MainActivity : ComponentActivity() {
    private val gainPercent = MicService.gainPercent
    private val mutedState = MicService.muted
    private lateinit var scanButton: LiquidPill
    private lateinit var pairedText: TextView
    private lateinit var formatText: TextView
    private lateinit var pulse: PulseView
    private lateinit var micLogo: android.widget.ImageView
    private val disconnectRed = Color.rgb(225, 30, 45)
    private lateinit var status: TextView
    private lateinit var connectionHint: TextView
    private lateinit var startButton: LiquidPill
    private lateinit var dot: View
    private lateinit var meter: View
    private lateinit var meterTrack: View
    private lateinit var gainLabel: TextView
    private lateinit var muteButton: LiquidPill

    private val bg get() = Colores.fondo
    private val panel get() = Colores.tarjeta
    private val green get() = Colores.verdeClaro
    private val muted get() = Colores.suave
    private val glassGray = Color.rgb(110, 128, 146)
    private val glassRed = Color.rgb(200, 70, 80)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Idioma.cargar(this)
        // Si el teléfono cambia de tema, Android vuelve a crear la pantalla y se lee aquí.
        Colores.cargar(this)
        window.statusBarColor = bg
        window.navigationBarColor = bg
        // Con tema claro, los iconos de las barras del sistema van oscuros.
        window.decorView.systemUiVisibility = if (Colores.claro)
            View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR or View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR else 0
        // Keep the dashboard fixed; the keyboard must not resize/reflow the controls.
        window.setSoftInputMode(android.view.WindowManager.LayoutParams.SOFT_INPUT_ADJUST_NOTHING or android.view.WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN)

        fun text(value: String, size: Float, color: Int, bold: Boolean = false) = TextView(this).apply {
            text = value; textSize = size; setTextColor(color)
            if (bold) setTypeface(null, Typeface.BOLD)
        }
        fun card(): LinearLayout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(12), dp(16), dp(12))
            background = rounded(panel, 18)
            // Los botones de vidrio crecen al presionarlos: que no se corten en el margen.
            clipToPadding = false
            clipChildren = false
        }

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, 0, 0, dp(12))
            setBackgroundColor(bg)
        }
        // All sections are direct children of the fixed dashboard: no scrolling list.
        val content = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, dp(8), 0, dp(14))
        }
        // Encabezado con el mismo logo que el icono de la app.
        val header = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(20), dp(28), dp(20), dp(6))
        }
        val logo = android.widget.FrameLayout(this)
        pulse = PulseView(this)
        logo.addView(pulse, android.widget.FrameLayout.LayoutParams(dp(84), dp(84)))
        // Solo el micrófono, sin el fondo del icono.
        micLogo = android.widget.ImageView(this).apply {
            setImageResource(
                if (Colores.claro) R.drawable.ic_mic_foreground_light else R.drawable.ic_mic_foreground
            )
        }
        logo.addView(micLogo, android.widget.FrameLayout.LayoutParams(dp(84), dp(84), Gravity.CENTER))
        header.addView(logo, LinearLayout.LayoutParams(dp(84), dp(84)).apply { marginEnd = dp(8) })
        val titles = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        titles.addView(text("DroidMic", 29f, Colores.texto, true))
        titles.addView(text(t("Tu teléfono como micrófono de Windows"), 13f, muted))
        header.addView(titles, LinearLayout.LayoutParams(0, -2, 1f))
        val settingsButton = text("\u2699", 26f, muted).apply {
            gravity = Gravity.CENTER
            contentDescription = t("Configuración")
            setOnClickListener { haptic(it); showSettings() }
        }
        header.addView(settingsButton, LinearLayout.LayoutParams(dp(44), dp(44)).apply { gravity = Gravity.TOP })

        val connection = card()
        connection.addView(text(t("ESTADO DE CONEXIÓN"), 11f, muted, true))
        val statusRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL
            setPadding(0, dp(12), 0, dp(4))
        }
        dot = View(this).apply { background = rounded(Color.rgb(105, 115, 125), 20); layoutParams = LinearLayout.LayoutParams(dp(9), dp(9)) }
        statusRow.addView(dot)
        status = text(t("Desconectado"), 18f, Colores.texto, true).apply { setPadding(dp(9), 0, 0, 0) }
        statusRow.addView(status)
        connection.addView(statusRow)
        connectionHint = text(t("Audio por Wi-Fi · UDP 50005"), 12f, muted)
        connection.addView(connectionHint)
        content.addView(connection)

        val pcCard = card()
        pcCard.addView(text(t("TU COMPUTADORA"), 11f, muted, true))
        pairedText = text("", 16f, Colores.texto, true).apply { setPadding(0, dp(12), 0, dp(2)) }
        pcCard.addView(pairedText)
        pcCard.addView(text(t("Se conecta escaneando el QR que muestra DroidMic en la PC."), 12f, muted))
        scanButton = LiquidPill(this, t("Escanear QR"), Colores.verde, panel, 14f, 40, true)
        scanButton.onClick = { haptic(scanButton); scanQr() }
        pcCard.addView(scanButton, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(4) })
        content.addView(pcCard, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(8) })

        val meterCard = card().apply { setPadding(dp(16), dp(12), dp(16), dp(12)) }
        meterCard.addView(text(t("NIVEL DE AUDIO"), 11f, muted, true))
        meter = View(this).apply {
            background = rounded(green, 20)
            layoutParams = LinearLayout.LayoutParams(0, dp(10))
        }
        val meterFrame = LinearLayout(this).apply {
            background = rounded(Colores.campo,20)
            addView(meter, LinearLayout.LayoutParams(0, dp(10)))
        }
        meterTrack = meterFrame
        meterCard.addView(meterFrame, LinearLayout.LayoutParams(-1, dp(10)).apply { topMargin = dp(14) })
        formatText = text("", 12f, muted).apply { setPadding(0, dp(10), 0, 0) }
        meterCard.addView(formatText)
        content.addView(meterCard, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(8) })

        val mirrorCard = card()
        val voiceRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL
            clipChildren = false
        }
        voiceRow.addView(text(t("Reducir ruido y reforzar mi voz"), 14f, Colores.texto),
            LinearLayout.LayoutParams(0, -2, 1f))
        val voiceToggle = LiquidSwitch(this, panel, Colores.verde)
        voiceToggle.contentDescription = t("Reducir ruido y reforzar mi voz")
        MicService.clearVoice.set(option("clear_voice", false))
        voiceToggle.set(MicService.clearVoice.get())
        voiceToggle.onToggle = {
            haptic(voiceToggle)
            MicService.clearVoice.set(voiceToggle.isChecked)
            getSharedPreferences("droidmic_settings", MODE_PRIVATE).edit()
                .putBoolean("clear_voice", voiceToggle.isChecked).apply()
        }
        voiceRow.addView(voiceToggle, LinearLayout.LayoutParams(dp(80), dp(52)))
        val voiceCard = card()
        voiceCard.addView(text(t("VOZ CLARA"), 11f, muted, true))
        voiceCard.addView(voiceRow, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(4) })
        voiceCard.addView(text(t("Reduce el ruido y sube tu voz sin saturar."), 12f, muted))
        content.addView(voiceCard, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(8) })

        mirrorCard.addView(text(t("ESCUCHARTE EN LA PC"), 11f, muted, true))
        val mirrorRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL
            clipChildren = false
        }
        mirrorRow.addView(text(t("Oír mi voz en la PC"), 14f, Colores.texto),
            LinearLayout.LayoutParams(0, -2, 1f))
        val mirrorToggle = LiquidSwitch(this, panel, Colores.verde)
        mirrorToggle.contentDescription = t("Oír mi voz en la PC")
        mirrorToggle.set(MicService.monitor.get())
        mirrorToggle.onToggle = {
            haptic(mirrorToggle)
            MicService.monitor.set(mirrorToggle.isChecked)
        }
        val mirrorHint = text(t("Suena en los audífonos de la PC mientras estás conectado."), 12f, muted)
        mirrorRow.addView(mirrorToggle, LinearLayout.LayoutParams(dp(80), dp(52)))
        mirrorCard.addView(mirrorRow, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(4) })
        mirrorCard.addView(mirrorHint)
        content.addView(mirrorCard, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(8) })

        val gainCard = card().apply { setPadding(dp(16), dp(11), dp(16), dp(10)) }
        val gainHeader = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
        }
        gainHeader.addView(text(t("GANANCIA DEL MICRÓFONO"), 11f, muted, true),
            LinearLayout.LayoutParams(0, -2, 1f))
        gainHeader.clipChildren = false
        muteButton = LiquidPill(this, t("MUTE"), glassGray, panel, 11f, 34, false)
        if (mutedState.get()) {
            muteButton.label = t("ACTIVAR")
            muteButton.color = glassRed
        }
        gainHeader.addView(muteButton, LinearLayout.LayoutParams(-2, -2))
        gainCard.addView(gainHeader)
        gainLabel = text("${gainPercent.get()}%", 15f, Colores.texto, true).apply { setPadding(0, dp(8), 0, 0) }
        gainCard.addView(gainLabel)
        muteButton.onClick = {
            haptic(muteButton)
            val nowMuted = !mutedState.get()
            mutedState.set(nowMuted)
            muteButton.label = t(if (nowMuted) "ACTIVAR" else "MUTE")
            muteButton.color = if (nowMuted) glassRed else glassGray
        }
        val gain = LiquidGain(this, panel, Colores.verde, gainPercent.get(), 200) { value ->
            gainPercent.set(value)
            gainLabel.text = "${value}%"
        }
        gain.contentDescription = t("GANANCIA DEL MICRÓFONO")
        gainCard.addView(gain, LinearLayout.LayoutParams(-1, -2))
        gainCard.addView(text(t("Ajusta cuánto se amplifica tu voz. 100% = nivel original."), 11f, muted))
        content.addView(gainCard, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(8) })

        // El botón flota sobre la lista; las tarjetas pasan por detrás del vidrio.
        content.addView(text(t("Teléfono y PC deben estar en la misma red Wi-Fi."), 11f, muted).apply {
            gravity = Gravity.CENTER; setPadding(0, dp(10), 0, 0)
        })
        content.setPadding(dp(20), dp(8), dp(20), dp(84)) // para que lo último no quede tapado
        val area = android.widget.FrameLayout(this).apply { clipChildren = false }
        val scroll = android.widget.ScrollView(this).apply {
            setBackgroundColor(bg)
            isVerticalScrollBarEnabled = false // sin la línea de posición
            addView(content)
        }
        // El vidrio captura esta capa fija (con fondo opaco) y no el ScrollView directamente:
        // capturar la vista que se desplaza recortaba el material al bajar.
        val backdrop = android.widget.FrameLayout(this).apply { setBackgroundColor(bg) }
        backdrop.addView(scroll, android.widget.FrameLayout.LayoutParams(-1, -1))
        area.addView(backdrop, android.widget.FrameLayout.LayoutParams(-1, -1))
        // El vidrio refracta la lista que pasa por detrás.
        startButton = LiquidPill(this, t("Conectar micrófono"), Colores.verde, bg, 15f, 46, true, backdrop)
        area.addView(startButton, android.widget.FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM).apply {
            setMargins(dp(24), 0, dp(24), dp(6))
        })
        // El encabezado flota sobre la lista, con desenfoque de lo que pasa por debajo.
        val blur = HeaderBlur(this, backdrop, bg)
        area.addView(blur, android.widget.FrameLayout.LayoutParams(-1, dp(120), Gravity.TOP))
        area.addView(header, android.widget.FrameLayout.LayoutParams(-1, -2, Gravity.TOP))
        scroll.setOnScrollChangeListener { _, _, _, _, _ -> blur.invalidate(); startButton.refresh() }
        // La lista empieza justo debajo del encabezado, sea cual sea su altura.
        header.addOnLayoutChangeListener { _, _, top, _, bottom, _, _, _, _ ->
            val height = bottom - top
            if (content.paddingTop != height + dp(8)) header.post {
                content.setPadding(dp(20), height + dp(8), dp(20), dp(84))
                blur.layoutParams = blur.layoutParams.apply { this.height = height + dp(18) }
            }
        }
        // Se redibuja cuando termina la animación de entrada.
        blur.postDelayed({ blur.invalidate(); startButton.refresh() }, 900)
        root.addView(area, LinearLayout.LayoutParams(-1, 0, 1f))
        setContentView(root)

        // Entrada: las secciones aparecen una tras otra.
        if (savedInstanceState == null) {
            for (i in 0 until content.childCount) {
                val section = content.getChildAt(i)
                section.alpha = 0f
                section.translationY = dp(18).toFloat()
                section.animate().alpha(1f).translationY(0f)
                    .setStartDelay(i * 70L).setDuration(320)
                    .setInterpolator(DecelerateInterpolator()).start()
            }
        }

        startButton.onClick = {
            haptic(startButton)
            if (MicService.running) stopMic() else requestAndStart()
        }
    }

    private fun dp(v: Int) = (v * resources.displayMetrics.density).toInt()
    private fun rounded(color: Int, radius: Int) = GradientDrawable().apply {
        setColor(color); cornerRadius = dp(radius).toFloat()
    }

    private fun animateMeter(level: Float) {
        val width = meterTrack.width
        if (width <= 0) return
        val target = (width * level.coerceIn(0f, 1f)).toInt().coerceAtLeast(dp(3))
        val params = meter.layoutParams
        android.animation.ValueAnimator.ofInt(params.width, target).apply {
            duration = 90
            interpolator = DecelerateInterpolator()
            addUpdateListener { params.width = it.animatedValue as Int; meter.layoutParams = params }
            start()
        }
    }

    private fun requestAndStart() {
        val wanted = mutableListOf(Manifest.permission.RECORD_AUDIO)
        if (Build.VERSION.SDK_INT >= 33) wanted.add(Manifest.permission.POST_NOTIFICATIONS)
        val missing = wanted.filter { checkSelfPermission(it) != PackageManager.PERMISSION_GRANTED }
        if (missing.isNotEmpty()) {
            requestPermissions(missing.toTypedArray(), 10); return
        }
        startMic()
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        // Sin permiso de notificaciones igual funciona; el del micrófono es obligatorio.
        if (requestCode == 10 && grantResults.isNotEmpty() &&
            checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED
        ) startMic()
    }

    private fun startMic() {
        val prefs = getSharedPreferences("droidmic_settings", MODE_PRIVATE)
        val host = prefs.getString("last_ip", "").orEmpty()
        val code = prefs.getString("pair_code", "").orEmpty()
        // Sin emparejar todavía: se abre la cámara para leer el QR.
        if (host.isBlank() || code.length != 8) { scanQr(); return }
        playSound(R.raw.connect)
        startForegroundService(
            Intent(this, MicService::class.java)
                .putExtra(MicService.EXTRA_HOST, host)
                .putExtra(MicService.EXTRA_CODE, code)
                .putExtra(MicService.EXTRA_QUALITY, quality())
        )
    }

    private fun option(key: String, default: Boolean) =
        getSharedPreferences("droidmic_settings", MODE_PRIVATE).getBoolean(key, default)

    // 0 = ligera, 1 = alta, 2 = pura.
    private fun quality() =
        getSharedPreferences("droidmic_settings", MODE_PRIVATE).getInt("quality", 1)

    private fun showPairing() {
        val prefs = getSharedPreferences("droidmic_settings", MODE_PRIVATE)
        val host = prefs.getString("last_ip", "").orEmpty()
        val paired = host.isNotBlank() && prefs.getString("pair_code", "").orEmpty().length == 8
        pairedText.text = if (paired) "${t("PC emparejada")} · $host" else t("Sin emparejar")
        formatText.text = if (quality() == 0) "16 kHz · Mono · 16-bit" else "48 kHz · Mono · 16-bit"
    }

    private fun haptic(view: View) {
        if (option("vibration", true)) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
    }

    private val field get() = Colores.campo

    // Botón plano redondeado, con onda al tocarlo.
    private fun pressable(color: Int, radius: Int) = android.graphics.drawable.RippleDrawable(
        android.content.res.ColorStateList.valueOf(Color.argb(60, 255, 255, 255)),
        rounded(color, radius), null
    )

    // Ventana emergente: la lista pasa por debajo del título desenfocado
    // y de dos botones de vidrio que flotan abajo.
    private fun styledDialog(
        title: String, body: View, cancel: LiquidPill, save: LiquidPill, backdrop: android.widget.FrameLayout
    ): android.app.Dialog {
        val dialog = ComponentDialog(this) // los controles de Compose lo necesitan
        dialog.requestWindowFeature(android.view.Window.FEATURE_NO_TITLE)
        val box = android.widget.FrameLayout(this).apply {
            background = rounded(panel, 26)
            clipToOutline = true // todo respeta las esquinas redondas
            foreground = rounded(Color.TRANSPARENT, 26).apply { setStroke(dp(1), Colores.borde) }
        }
        val header = TextView(this).apply {
            text = title; textSize = 20f; setTextColor(Colores.texto)
            setTypeface(null, Typeface.BOLD)
            setPadding(dp(20), dp(20), dp(20), dp(14))
            isClickable = true // que no se pueda tocar lo que está oculto debajo
        }
        val anyHeight = View.MeasureSpec.makeMeasureSpec(0, View.MeasureSpec.UNSPECIFIED)
        header.measure(anyHeight, anyHeight)
        val top = header.measuredHeight
        // Abajo queda espacio para que lo último no quede tapado por los botones.
        body.setPadding(dp(20), top, dp(20), dp(84))
        val scroller = android.widget.ScrollView(this).apply {
            isVerticalScrollBarEnabled = false
            addView(body)
        }
        backdrop.addView(scroller, android.widget.FrameLayout.LayoutParams(-1, -2))
        box.addView(backdrop, android.widget.FrameLayout.LayoutParams(-1, -2))
        val blur = HeaderBlur(this, backdrop, panel)
        box.addView(blur, android.widget.FrameLayout.LayoutParams(-1, top + dp(18), Gravity.TOP))
        box.addView(header, android.widget.FrameLayout.LayoutParams(-1, -2, Gravity.TOP))
        // Cada botón trae 6 dp de margen propio para crecer al presionarlo.
        val actions = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        actions.addView(cancel, LinearLayout.LayoutParams(0, -2, 1f))
        actions.addView(save, LinearLayout.LayoutParams(0, -2, 1f))
        box.addView(actions, android.widget.FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM).apply {
            setMargins(dp(14), 0, dp(14), dp(12))
        })
        val redraw = { blur.invalidate(); cancel.refresh(); save.refresh() }
        scroller.setOnScrollChangeListener { _, _, _, _, _ -> redraw() }
        scroller.addOnLayoutChangeListener { _, _, _, _, _, _, _, _, _ -> box.post { redraw() } }
        // Los controles de Compose tardan un momento en dibujarse por primera vez.
        box.postDelayed({ redraw() }, 120)
        box.postDelayed({ redraw() }, 450)
        dialog.setContentView(box)
        dialog.window?.apply {
            setBackgroundDrawable(android.graphics.drawable.ColorDrawable(Color.TRANSPARENT))
            setDimAmount(0.7f)
        }
        return dialog
    }

    private fun showStyled(dialog: android.app.Dialog) {
        dialog.show()
        // El ancho se fija después de mostrarla; si no, Android la deja angosta.
        dialog.window?.setLayout(resources.displayMetrics.widthPixels - dp(40), -2)
    }

    private fun showSettings() {
        val prefs = getSharedPreferences("droidmic_settings", MODE_PRIVATE)
        val body = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        val backdrop = android.widget.FrameLayout(this).apply { setBackgroundColor(panel) }
        val cancel = LiquidPill(this, t("Cancelar"), disconnectRed, panel, 15f, 46, true, backdrop)
        val save = LiquidPill(this, t("Guardar"), Colores.verde, panel, 15f, 46, true, backdrop)
        // Vuelve a copiar la lista cuando algo cambia sin desplazarla.
        fun redrawGlass() {
            for (wait in longArrayOf(16, 150, 400)) body.postDelayed({
                cancel.refresh(); save.refresh()
            }, wait)
        }
        body.addView(TextView(this).apply {
            text = t("Idioma"); textSize = 13f; setTextColor(muted)
            setPadding(0, 0, 0, dp(8))
        })

        lateinit var language: LiquidSelector
        language = LiquidSelector(this, listOf("Español", "English"), if (Idioma.ingles) 1 else 0, Colores.verde) {
            haptic(language)
            redrawGlass()
        }
        body.addView(language, LinearLayout.LayoutParams(-1, -2))

        body.addView(TextView(this).apply {
            text = t("Apariencia"); textSize = 13f; setTextColor(muted)
            setPadding(0, dp(6), 0, 0)
        })
        lateinit var theme: LiquidSelector
        theme = LiquidSelector(
            this, listOf(t("Sistema"), t("Oscuro"), t("Claro")), Colores.opcion(this), Colores.verde
        ) {
            haptic(theme)
            redrawGlass()
        }
        body.addView(theme, LinearLayout.LayoutParams(-1, -2))

        fun toggle(label: String, key: String, default: Boolean): LiquidSwitch {
            val row = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL
                background = rounded(field, 14)
                setPadding(dp(14), dp(6), dp(6), dp(6))
                clipChildren = false
            }
            row.addView(TextView(this).apply {
                text = t(label); textSize = 14f; setTextColor(Colores.texto)
            }, LinearLayout.LayoutParams(0, -2, 1f))
            val control = LiquidSwitch(this, field, Colores.verde)
            control.contentDescription = t(label)
            control.set(prefs.getBoolean(key, default))
            control.onToggle = { haptic(control); redrawGlass() }
            row.addView(control, LinearLayout.LayoutParams(dp(80), dp(52)))
            body.addView(row, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(8) })
            return control
        }
        val sounds = toggle("Sonidos al conectar", "sounds", true)
        val vibration = toggle("Vibrar al tocar botones", "vibration", true)
        val keepScreen = toggle("Pantalla encendida al transmitir", "keep_screen", false)

        body.addView(TextView(this).apply {
            text = t("Calidad de audio"); textSize = 13f; setTextColor(muted)
            setPadding(0, dp(16), 0, 0)
        })
        var chosenQuality = quality()
        val options = ArrayList<LinearLayout>()
        fun paintOptions() = options.forEachIndexed { index, row ->
            row.background = pressable(if (index == chosenQuality) Colores.verde else field, 14)
            row.isSelected = index == chosenQuality
            val color = if (index == chosenQuality) Color.WHITE else Colores.texto
            (row.getChildAt(0) as TextView).setTextColor(color)
            (row.getChildAt(1) as TextView).setTextColor(color)
            row.getChildAt(1).alpha = 0.8f
        }
        listOf(
            "Ligera" to "16 kHz. Voz clara y menos datos, para Wi-Fi débil.",
            "Alta" to "48 kHz. La recomendada para llamadas y juegos.",
            "Pura" to "48 kHz sin filtros del teléfono. Puede sonar más bajo."
        ).forEachIndexed { index, (name, detail) ->
            val row = LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(dp(14), dp(10), dp(14), dp(10))
                setOnClickListener { haptic(it); chosenQuality = index; paintOptions(); redrawGlass() }
            }
            row.addView(TextView(this).apply {
                text = t(name); textSize = 15f; setTextColor(Color.WHITE)
                setTypeface(null, Typeface.BOLD)
            })
            row.addView(TextView(this).apply {
                text = t(detail); textSize = 12f; setTextColor(Color.argb(200, 255, 255, 255))
            })
            options.add(row)
            body.addView(row, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(8) })
        }
        paintOptions()
        if (MicService.running) body.addView(TextView(this).apply {
            text = t("La calidad cambia la próxima vez que conectes."); textSize = 12f
            setTextColor(muted); setPadding(0, dp(8), 0, 0)
        })

        addAbout(body) { redrawGlass() }

        lateinit var dialog: android.app.Dialog
        cancel.onClick = { haptic(cancel); dialog.dismiss() }
        save.onClick = {
            haptic(save)
            val wantsEnglish = language.selected == 1
            val languageChanged = wantsEnglish != Idioma.ingles
            val themeChanged = Colores.esClaro(this, theme.selected) != Colores.claro
            prefs.edit()
                .putInt("theme", theme.selected)
                .putBoolean("light_theme", Colores.esClaro(this, theme.selected))
                .putString("lang", if (wantsEnglish) "en" else "es")
                .putBoolean("sounds", sounds.isChecked)
                .putBoolean("vibration", vibration.isChecked)
                .putBoolean("keep_screen", keepScreen.isChecked)
                .putInt("quality", chosenQuality)
                .apply()
            Idioma.cargar(this)
            dialog.dismiss()
            if (languageChanged) {
                // La notificación también cambia de idioma si está transmitiendo.
                if (MicService.running) startService(
                    Intent(this, MicService::class.java).setAction(MicService.ACTION_REFRESH)
                )
            }
            if (languageChanged || themeChanged) recreate() else showState()
        }
        dialog = styledDialog(t("Configuración"), body, cancel, save, backdrop)
        settingsDialog = dialog
        showStyled(dialog)
    }

    // Acerca de: versión, privacidad y créditos. Las licencias se abren ahí mismo.
    private fun addAbout(body: LinearLayout, changed: () -> Unit) {
        val version = packageManager.getPackageInfo(packageName, 0).versionName
        fun line(value: String, size: Float, color: Int, top: Int) = TextView(this).apply {
            text = value; textSize = size; setTextColor(color)
            setPadding(0, dp(top), 0, 0)
            body.addView(this, LinearLayout.LayoutParams(-1, -2))
        }
        line(t("Acerca de"), 13f, muted, 16)
        line("DroidMic $version", 15f, Colores.texto, 6)
        line(t("El audio va cifrado de tu teléfono a tu PC por tu red Wi-Fi."), 12f, muted, 4)
        line(t("El escáner de QR es de Google (ML Kit), que puede enviar a Google datos del dispositivo y de uso."), 12f, muted, 4)
        line(t("Efectos de vidrio: AndroidLiquidGlass de Kyant (Apache 2.0)."), 12f, muted, 4)
        line(t("En la PC usa VB-CABLE de VB-Audio (donationware): www.vb-cable.com"), 12f, muted, 4)
        val open = line(t("Ver licencias"), 14f, Colores.verde, 12)
        open.setTypeface(null, Typeface.BOLD)
        val licenses = line("", 11f, muted, 8)
        licenses.visibility = View.GONE
        open.setOnClickListener {
            haptic(it)
            if (licenses.text.isEmpty()) {
                licenses.text = assets.open("licencias.txt").bufferedReader().use { r -> r.readText() }
            }
            val show = licenses.visibility != View.VISIBLE
            licenses.visibility = if (show) View.VISIBLE else View.GONE
            open.text = t(if (show) "Ocultar licencias" else "Ver licencias")
            changed()
        }
    }

    private var settingsDialog: android.app.Dialog? = null

    override fun onDestroy() {
        // Al cambiar el tema del teléfono con Ajustes abierto, se cierra antes de recrear.
        settingsDialog?.dismiss()
        super.onDestroy()
    }

    private fun playSound(resource: Int) {
        if (!option("sounds", true)) return
        android.media.MediaPlayer.create(this, resource)?.apply {
            setOnCompletionListener { it.release() }
            start()
        }
    }

    private fun stopMic() {
        playSound(R.raw.disconnect)
        stopService(Intent(this, MicService::class.java))
    }

    private fun showState() {
        val running = MicService.running
        status.text = t(MicService.status)
        connectionHint.text = if (running && MicService.status == "La PC no responde")
            t("Revisa que la PC esté recibiendo o vuelve a escanear el QR.")
        else t("Audio por Wi-Fi · UDP 50005")
        startButton.label = t(if (running) "Desconectar" else "Conectar micrófono")
        showPairing()
        scanButton.active = !running
        pulse.setActive(running)
        // El vidrio no se atenúa solo al desactivarse.
        scanButton.alpha = if (running) 0.45f else 1f
        dot.background = rounded(
            when {
                running && MicService.receiving -> green
                running -> Color.rgb(240, 180, 60)
                MicService.status.startsWith("Error:") -> Color.rgb(230, 90, 90)
                else -> Color.rgb(105, 115, 125)
            }, 20
        )
        animateButton(running)
        val awake = android.view.WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
        if (running && option("keep_screen", false)) window.addFlags(awake) else window.clearFlags(awake)
        if (!running) {
            animateMeter(0f)
            micLogo.animate().scaleX(1f).scaleY(1f).setDuration(200).start()
        }
    }

    // El botón cambia suavemente de verde (conectar) a rojo (desconectar).
    // El botón cambia de color con una transición suave.
    private fun animateButton(running: Boolean) {
        startButton.color = if (running) disconnectRed else Colores.verde
        startButton.refresh()
    }

    // Lee el QR de la PC y llena la IP y el código.
    private fun scanQr() {
        scanning = true
        val options = GmsBarcodeScannerOptions.Builder()
            .setBarcodeFormats(Barcode.FORMAT_QR_CODE)
            .build()
        GmsBarcodeScanning.getClient(this, options).startScan()
            .addOnSuccessListener { barcode -> applyQr(barcode.rawValue) }
            .addOnFailureListener {
                status.text = t("No se pudo abrir el escáner. Intenta otra vez.")
            }
    }

    private fun applyQr(value: String?) {
        if (MicService.running) return
        val uri = android.net.Uri.parse(value ?: "")
        val valid = uri.scheme == "droidmic" && uri.host == "pair"
        val ip = if (valid) uri.getQueryParameter("ip") else null
        val code = if (valid) uri.getQueryParameter("code") else null
        if (ip.isNullOrBlank() || code == null || code.length != 8) {
            status.text = t("Ese QR no es de DroidMic")
            return
        }
        getSharedPreferences("droidmic_settings", MODE_PRIVATE).edit()
            .putString("last_ip", ip).putString("pair_code", code.uppercase()).apply()
        showPairing()
        // Se espera un momento a que la app vuelva al frente antes de usar el micrófono.
        window.decorView.postDelayed({
            if (!isFinishing && !MicService.running) requestAndStart()
        }, 400)
    }

    private var scanning = false

    // El icono del teléfono sigue el tema elegido en la app.
    private fun updateLauncherIcon() {
        val light = option("light_theme", false)
        fun set(name: String, enabled: Boolean) {
            val component = android.content.ComponentName(this, "com.droidmic.$name")
            val wanted = if (enabled) PackageManager.COMPONENT_ENABLED_STATE_ENABLED
            else PackageManager.COMPONENT_ENABLED_STATE_DISABLED
            val current = packageManager.getComponentEnabledSetting(component)
            // Sin cambios previos, el estado es el del manifiesto: activo solo el oscuro.
            val isOn = if (current == PackageManager.COMPONENT_ENABLED_STATE_DEFAULT) name == "LauncherDark"
            else current == PackageManager.COMPONENT_ENABLED_STATE_ENABLED
            if (isOn != enabled)
                packageManager.setComponentEnabledSetting(component, wanted, PackageManager.DONT_KILL_APP)
        }
        // Primero se activa el nuevo, para que nunca falte el icono.
        set(if (light) "LauncherLight" else "LauncherDark", true)
        set(if (light) "LauncherDark" else "LauncherLight", false)
    }

    override fun onStart() {
        super.onStart()
        scanning = false
        MicService.onChange = { showState() }
        MicService.onLevel = {
            animateMeter(it)
            // El micrófono crece un poco con tu voz.
            val scale = 1f + it.coerceIn(0f, 1f) * 0.2f
            micLogo.animate().scaleX(scale).scaleY(scale).setDuration(90).start()
        }
        showState()
    }

    override fun onStop() {
        MicService.onChange = null
        MicService.onLevel = null
        pulse.setActive(false)
        // El icono del teléfono se cambia al salir: hacerlo en pantalla puede cerrar la app.
        if (!scanning && !isChangingConfigurations) updateLauncherIcon()
        super.onStop()
    }



}
