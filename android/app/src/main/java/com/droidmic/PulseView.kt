package com.droidmic

import android.animation.ValueAnimator
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.view.View
import android.view.animation.LinearInterpolator

/** Ondas que salen detrás del logo mientras el micrófono está conectado. */
class PulseView(context: Context) : View(context) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = 3 * resources.displayMetrics.density
    }
    private var phase = 0f
    private var animator: ValueAnimator? = null

    fun setActive(active: Boolean) {
        if (active == (animator != null)) return
        animator?.cancel()
        animator = if (!active) null else ValueAnimator.ofFloat(0f, 1f).apply {
            duration = 1600
            repeatCount = ValueAnimator.INFINITE
            interpolator = LinearInterpolator()
            addUpdateListener { phase = it.animatedValue as Float; invalidate() }
            start()
        }
        invalidate()
    }

    override fun onDraw(canvas: Canvas) {
        if (animator == null) return
        val inner = width * 0.32f
        val outer = width * 0.5f - paint.strokeWidth
        for (offset in floatArrayOf(0f, 0.5f)) {
            val p = (phase + offset) % 1f
            val c = Colores.verdeClaro
            paint.color = Color.argb((220 * (1 - p)).toInt(), Color.red(c), Color.green(c), Color.blue(c))
            canvas.drawCircle(width / 2f, height / 2f, inner + (outer - inner) * p, paint)
        }
    }
}
