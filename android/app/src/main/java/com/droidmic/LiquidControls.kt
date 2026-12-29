package com.droidmic

import android.content.Context
import android.view.View
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shadow
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.droidmic.liquid.LiquidButton
import com.droidmic.liquid.LiquidSegmented
import com.kyant.backdrop.backdrops.rememberCanvasBackdrop

/**
 * El LiquidButton de Kyant como vista. Con [source], el vidrio refracta esa vista
 * (la lista que pasa por detrás); sin ella, el color de la tarjeta.
 */
class LiquidPill(
    context: Context,
    text: String,
    color: Int,
    private val rowColor: Int,
    private val textSize: Float,
    private val heightDp: Int,
    private val fill: Boolean,
    private val source: View? = null
) : LiquidHost(context) {
    var label by mutableStateOf(text)
    var color by mutableIntStateOf(color)
    var active by mutableStateOf(true)
    var onClick: (() -> Unit)? = null
    private var frame by mutableIntStateOf(0)

    /** Vuelve a copiar lo que hay detrás (al deslizar la lista). */
    fun refresh() {
        frame++
    }

    private val here = IntArray(2)
    private val there = IntArray(2)
    private val drawBehindGlass: DrawScope.() -> Unit = {
        val behind = source
        if (behind == null) {
            drawRect(Color(rowColor))
        } else {
            frame // leerlo aquí hace que se redibuje cuando cambia
            getLocationInWindow(here)
            behind.getLocationInWindow(there)
            drawIntoCanvas {
                val canvas = it.nativeCanvas
                canvas.save()
                canvas.translate(
                    (there[0] - here[0]) - MARGIN.dp.toPx(),
                    (there[1] - here[1]) - MARGIN.dp.toPx()
                )
                behind.draw(canvas)
                canvas.restore()
            }
        }
    }

    @Composable
    override fun Content() {
        val tint by animateColorAsState(Color(color), tween(260), label = "color")
        Box(Modifier.padding(MARGIN.dp)) {
            LiquidButton(
                onClick = { if (active) onClick?.invoke() },
                backdrop = rememberCanvasBackdrop(drawBehindGlass),
                modifier = (if (fill) Modifier.fillMaxWidth() else Modifier).height(heightDp.dp),
                isInteractive = active,
                tint = tint
            ) {
                BasicText(
                    label,
                    style = TextStyle(
                        color = Color.White,
                        fontSize = textSize.sp,
                        fontWeight = FontWeight.Medium,
                        shadow = Shadow(Color.Black.copy(alpha = 0.35f), Offset(0f, 2f), 6f)
                    )
                )
            }
        }
    }

    companion object {
        /** Espacio alrededor del botón para que pueda crecer al presionarlo. */
        const val MARGIN = 6
    }
}

/** Selector de opciones con pastilla de vidrio. No dibuja nada fuera de sus límites. */
class LiquidSelector(
    context: Context,
    private val options: List<String>,
    initial: Int,
    private val accent: Int,
    private val onSelect: () -> Unit
) : LiquidHost(context) {
    private var index by mutableIntStateOf(initial)
    val selected: Int get() = index

    private val readIndex: () -> Int = { index }
    private val select: (Int) -> Unit = {
        if (it != index) {
            index = it
            onSelect()
        }
    }

    @Composable
    override fun Content() {
        LiquidSegmented(
            options = options,
            selectedIndex = readIndex,
            onSelect = select,
            accentColor = Color(accent),
            containerColor = Color(Colores.campo),
            textColor = Color(Colores.texto),
            modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp)
        )
    }
}
