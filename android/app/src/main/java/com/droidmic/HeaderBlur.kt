package com.droidmic

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.PorterDuff
import android.graphics.PorterDuffXfermode
import android.graphics.RenderEffect
import android.graphics.RenderNode
import android.graphics.Shader
import android.os.Build
import android.view.View

/**
 * Fondo del encabezado al estilo iOS: lo que pasa por debajo se ve borroso y
 * el efecto se desvanece hacia abajo. En Android 11 o menor queda solo el degradado.
 */
class HeaderBlur(context: Context, private val source: View, private val tint: Int) : View(context) {
    private val node: Any? = if (Build.VERSION.SDK_INT >= 31) RenderNode("header") else null
    private val fade = Paint().apply { xfermode = PorterDuffXfermode(PorterDuff.Mode.DST_IN) }
    private val shade = Paint()

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        fade.shader = LinearGradient(0f, 0f, 0f, h.toFloat(),
            intArrayOf(Color.BLACK, Color.BLACK, Color.TRANSPARENT), floatArrayOf(0f, 0.65f, 1f), Shader.TileMode.CLAMP)
        fun alpha(a: Int) = Color.argb(a, Color.red(tint), Color.green(tint), Color.blue(tint))
        shade.shader = LinearGradient(0f, 0f, 0f, h.toFloat(),
            intArrayOf(alpha(225), alpha(165), alpha(0)), floatArrayOf(0f, 0.65f, 1f), Shader.TileMode.CLAMP)
    }

    override fun onDraw(canvas: Canvas) {
        if (width == 0 || height == 0) return
        if (Build.VERSION.SDK_INT >= 31 && canvas.isHardwareAccelerated) drawBlur(canvas)
        canvas.drawRect(0f, 0f, width.toFloat(), height.toFloat(), shade)
    }

    @android.annotation.TargetApi(31)
    private fun drawBlur(canvas: Canvas) {
        val blurred = node as RenderNode
        blurred.setPosition(0, 0, width, height)
        val recording = blurred.beginRecording()
        try {
            recording.drawColor(tint)
            source.draw(recording) // misma esquina superior que esta vista
        } finally {
            blurred.endRecording()
        }
        val radius = 16f * resources.displayMetrics.density
        blurred.setRenderEffect(RenderEffect.createBlurEffect(radius, radius, Shader.TileMode.CLAMP))
        val layer = canvas.saveLayer(0f, 0f, width.toFloat(), height.toFloat(), null)
        canvas.drawRenderNode(blurred)
        canvas.drawRect(0f, 0f, width.toFloat(), height.toFloat(), fade)
        canvas.restoreToCount(layer)
    }
}
