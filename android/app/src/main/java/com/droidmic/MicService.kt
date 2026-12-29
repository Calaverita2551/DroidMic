package com.droidmic

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.graphics.Color
import android.graphics.drawable.Icon
import android.media.AudioFormat
import android.media.AudioManager
import android.media.AudioRecord
import android.media.MediaRecorder
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import android.os.SystemClock
import com.droidmic.Idioma.t
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.InetAddress
import java.net.SocketTimeoutException
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
import javax.crypto.Cipher
import javax.crypto.SecretKeyFactory
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.PBEKeySpec
import javax.crypto.spec.SecretKeySpec
import kotlin.concurrent.thread
import kotlin.math.sqrt

/** Captura y envía el audio aunque la pantalla esté apagada o uses otra app. */
class MicService : Service() {
    companion object {
        const val EXTRA_HOST = "host"
        const val EXTRA_CODE = "code"
        const val EXTRA_QUALITY = "quality"
        private const val HEADER = 16
        private const val ACTION_STOP = "com.droidmic.STOP"
        const val ACTION_REFRESH = "com.droidmic.REFRESH"
        private const val CHANNEL = "droidmic_live"
        private const val NOTIFICATION_ID = 1

        val gainPercent = AtomicInteger(100)
        val muted = AtomicBoolean(false)
        // Reducción de ruido y refuerzo de voz (ver VozClara).
        val clearVoice = AtomicBoolean(false)
        // Pide a la PC que reproduzca tu voz en sus audífonos.
        val monitor = AtomicBoolean(false)


        // La pantalla lee este estado; solo se modifica desde el hilo principal.
        var running = false
            private set
        var status = "Desconectado"
            private set
        // true mientras la PC confirma que le llega el audio.
        var receiving = false
            private set
        var onChange: (() -> Unit)? = null
        var onLevel: ((Float) -> Unit)? = null
    }

    private val main = Handler(Looper.getMainLooper())
    private var session: AtomicBoolean? = null
    private var currentHost = ""
    private var wakeLock: PowerManager.WakeLock? = null
    private var wifiLock: WifiManager.WifiLock? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val host = intent?.getStringExtra(EXTRA_HOST)
        val code = intent?.getStringExtra(EXTRA_CODE)
        Idioma.cargar(this)
        if (intent?.action == ACTION_REFRESH) {
            // Cambió el idioma: se vuelve a dibujar la notificación.
            if (session != null) getSystemService(NotificationManager::class.java)
                .notify(NOTIFICATION_ID, notification(currentHost))
            else stopSelf()
            return START_NOT_STICKY
        }
        if (intent?.action == ACTION_STOP || host == null || code == null) {
            finish("Desconectado")
            return START_NOT_STICKY
        }
        if (session != null) return START_NOT_STICKY
        currentHost = host
        try {
            if (Build.VERSION.SDK_INT >= 30) {
                startForeground(NOTIFICATION_ID, notification(host), ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE)
            } else {
                startForeground(NOTIFICATION_ID, notification(host))
            }
        } catch (e: Exception) {
            finish("Error: ${e.message}")
            return START_NOT_STICKY
        }
        acquireLocks()
        val active = AtomicBoolean(true)
        session = active
        update(true, "Conectando…")
        val quality = intent?.getIntExtra(EXTRA_QUALITY, 1) ?: 1
        thread(name = "DroidMicAudio") { stream(host, code, quality, active) }
        return START_NOT_STICKY
    }

    private fun stream(host: String, code: String, quality: Int, active: AtomicBoolean) {
        var recorder: AudioRecord? = null
        var socket: DatagramSocket? = null
        try {
            // Ligera manda a 16 kHz (la PC la convierte); las otras dos a 48 kHz.
            val rate = if (quality == 0) 16000 else 48000
            val chunk = rate / 50 // 20 ms
            val version = if (quality == 0) "1" else "3"
            val plain = "DMA$version".toByteArray()
            val mirrored = "DMM$version".toByteArray()
            // "Pura" pide el micrófono sin procesar, si el teléfono lo ofrece.
            val unprocessed = quality == 2 && getSystemService(AudioManager::class.java)
                .getProperty(AudioManager.PROPERTY_SUPPORT_AUDIO_SOURCE_UNPROCESSED) == "true"
            val source = if (unprocessed) MediaRecorder.AudioSource.UNPROCESSED
                else MediaRecorder.AudioSource.VOICE_RECOGNITION
            val minBytes = AudioRecord.getMinBufferSize(rate, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT)
            val bufferBytes = maxOf(minBytes, chunk * 2 * 4)
            if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
                throw SecurityException("Falta el permiso del micrófono")
            }
            recorder = AudioRecord(source, rate, AudioFormat.CHANNEL_IN_MONO, AudioFormat.ENCODING_PCM_16BIT, bufferBytes)
            check(recorder.state == AudioRecord.STATE_INITIALIZED) { "No se pudo iniciar el micrófono" }
            val enhancer = VozClara(rate)
            socket = DatagramSocket()
            val address = InetAddress.getByName(host)
            val samples = ShortArray(chunk)
            // "DMA3" · sesión · secuencia · audio cifrado · etiqueta (16 bytes)
            val bytes = ByteBuffer.allocate(samples.size * 2).order(ByteOrder.LITTLE_ENDIAN)
            val output = ByteBuffer.allocate(HEADER + samples.size * 2 + 16).order(ByteOrder.LITTLE_ENDIAN)
            // La clave sale del código; tarda un instante a propósito.
            val key = SecretKeySpec(
                SecretKeyFactory.getInstance("PBKDF2WithHmacSHA256")
                    .generateSecret(PBEKeySpec(code.toCharArray(), "DroidMic-v3".toByteArray(), 100000, 256))
                    .encoded, "AES"
            )
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            val sessionId = System.currentTimeMillis()
            var sequence = 0
            val lastAck = AtomicLong(0)
            listenForAcks(socket, key, sessionId, active, lastAck)
            var pcState = 0 // 0 esperando · 1 recibiendo · 2 sin respuesta
            var meterTick = 0
            // Deja terminar el sonido de conexión para que no se transmita.
            Thread.sleep(350)
            if (!active.get()) return
            recorder.startRecording()
            val startedAt = SystemClock.elapsedRealtime()
            main.post { if (session === active) update(true, "Esperando a la PC…") }
            while (active.get()) {
                val count = recorder.read(samples, 0, samples.size, AudioRecord.READ_BLOCKING)
                check(count >= 0) { "Se perdió el micrófono ($count)" }
                if (count == 0) continue
                var gain = gainPercent.get() / 100f
                val clear = clearVoice.get()
                if (clear) {
                    // La ganancia va dentro, antes del limitador, para que no sature.
                    enhancer.process(samples, count, gain)
                    gain = 1f
                }
                val isMuted = muted.get()
                var sum = 0.0
                bytes.clear()
                for (i in 0 until count) {
                    val amplified = if (isMuted) 0 else
                        (samples[i] * gain).toInt().coerceIn(Short.MIN_VALUE.toInt(), Short.MAX_VALUE.toInt())
                    bytes.putShort(amplified.toShort())
                    val normalized = amplified / 32768.0
                    sum += normalized * normalized
                }
                output.clear()
                output.put(if (monitor.get()) mirrored else plain).putLong(sessionId).putInt(++sequence)
                val packet = output.array()
                // Sesión + secuencia (12 bytes) no se repiten: son el número único.
                cipher.init(Cipher.ENCRYPT_MODE, key, GCMParameterSpec(128, packet, 4, 12))
                cipher.updateAAD(packet, 0, HEADER)
                val sealed = cipher.doFinal(bytes.array(), 0, count * 2, packet, HEADER)
                socket.send(DatagramPacket(packet, HEADER + sealed, address, 50005))
                val now = SystemClock.elapsedRealtime()
                val ack = lastAck.get()
                val newState = when {
                    ack > 0 && now - ack < 2500 -> 1
                    ack > 0 || now - startedAt >= 2500 -> 2
                    else -> 0
                }
                if (newState != pcState) {
                    pcState = newState
                    main.post {
                        if (session === active) {
                            if (newState == 1) update(true, "La PC está recibiendo", true)
                            else update(true, "La PC no responde")
                        }
                    }
                }
                meterTick += count
                if (meterTick >= rate / 20) {
                    val level = (sqrt(sum / count).toFloat() * 3.2f).coerceIn(0.015f, 1f)
                    main.post { if (session === active) onLevel?.invoke(level) }
                    meterTick = 0
                }
            }
        } catch (e: Exception) {
            main.post { if (session === active) finish("Error: ${e.message}") }
        } finally {
            try { recorder?.stop() } catch (_: Exception) {}
            recorder?.release()
            socket?.close()
        }
    }

    // La PC contesta "DMK3" firmado con la misma clave cuando le llega el audio.
    private fun listenForAcks(
        socket: DatagramSocket, key: SecretKeySpec, sessionId: Long,
        active: AtomicBoolean, lastAck: AtomicLong
    ) {
        thread(name = "DroidMicAck") {
            val data = ByteArray(64)
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            var lastSequence = 0
            while (active.get() && !socket.isClosed) {
                try {
                    val packet = DatagramPacket(data, data.size)
                    socket.receive(packet)
                    if (packet.length != HEADER + 16 || String(data, 0, 4) != "DMK3") continue
                    val header = ByteBuffer.wrap(data, 4, 12).order(ByteOrder.LITTLE_ENDIAN)
                    val ackSession = header.long
                    val sequence = header.int
                    if (ackSession != (sessionId or Long.MIN_VALUE) || sequence <= lastSequence) continue
                    cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, data, 4, 12))
                    cipher.updateAAD(data, 0, HEADER)
                    cipher.doFinal(data, HEADER, 16) // falla si no lo firmó tu PC
                    lastSequence = sequence
                    lastAck.set(SystemClock.elapsedRealtime())
                } catch (_: SocketTimeoutException) {
                } catch (_: Exception) {
                    // Aviso dañado o socket cerrado: el ciclo decide si sigue.
                }
            }
        }
    }

    private fun notification(host: String): Notification {
        getSystemService(NotificationManager::class.java).createNotificationChannel(
            NotificationChannel(CHANNEL, t("Micrófono activo"), NotificationManager.IMPORTANCE_LOW)
        )
        val open = PendingIntent.getActivity(
            this, 0, Intent(this, MainActivity::class.java), PendingIntent.FLAG_IMMUTABLE
        )
        val stop = PendingIntent.getService(
            this, 1, Intent(this, MicService::class.java).setAction(ACTION_STOP), PendingIntent.FLAG_IMMUTABLE
        )
        return Notification.Builder(this, CHANNEL)
            .setSmallIcon(R.drawable.ic_stat_mic)
            .setLargeIcon(Icon.createWithResource(this,
                if (getSharedPreferences("droidmic_settings", MODE_PRIVATE).getBoolean("light_theme", false))
                    R.mipmap.ic_launcher_light else R.mipmap.ic_launcher))
            .setColor(Color.rgb(28, 122, 80))
            .setContentTitle(t("DroidMic está usando el micrófono"))
            .setContentText("${t("Enviando audio a")} $host")
            .setContentIntent(open)
            .setOngoing(true)
            .addAction(Notification.Action.Builder(null, t("Detener"), stop).build())
            .build()
    }

    // Mantienen el procesador y el Wi-Fi despiertos con la pantalla apagada.
    @Suppress("DEPRECATION")
    private fun acquireLocks() {
        wakeLock = getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "DroidMic:audio")
            .apply { setReferenceCounted(false); acquire() }
        wifiLock = applicationContext.getSystemService(WifiManager::class.java)
            .createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "DroidMic:wifi")
            .apply { setReferenceCounted(false); acquire() }
    }

    private fun update(isRunning: Boolean, text: String, pcReceiving: Boolean = false) {
        running = isRunning
        receiving = pcReceiving
        status = text
        onChange?.invoke()
    }

    private fun release() {
        session?.set(false)
        session = null
        wakeLock?.let { if (it.isHeld) it.release() }
        wifiLock?.let { if (it.isHeld) it.release() }
    }

    private fun finish(text: String) {
        release()
        update(false, text)
        stopForeground(STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    override fun onDestroy() {
        release()
        if (running) update(false, "Desconectado")
        super.onDestroy()
    }
}
