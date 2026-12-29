package com.droidmic

import android.content.Context
import android.view.MotionEvent
import android.view.ViewConfiguration
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.AbstractComposeView
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.toggleableState
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.unit.dp
import com.droidmic.liquid.LiquidSlider
import com.droidmic.liquid.LiquidToggle
import com.kyant.backdrop.backdrops.rememberCanvasBackdrop
import kotlin.math.abs

/** Vista base: evita que la lista se robe el gesto al deslizar de lado. */
abstract class LiquidHost(context: Context) : AbstractComposeView(context) {
    private var downX = 0f
    private var downY = 0f

    override fun dispatchTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                downX = event.x
                downY = event.y
                parent?.requestDisallowInterceptTouchEvent(true)
            }
            MotionEvent.ACTION_MOVE -> {
                // Si el dedo va hacia arriba o abajo, se devuelve el gesto a la lista.
                val dx = abs(event.x - downX)
                val dy = abs(event.y - downY)
                if (dy > ViewConfiguration.get(context).scaledTouchSlop && dy > dx)
                    parent?.requestDisallowInterceptTouchEvent(false)
            }
        }
        return super.dispatchTouchEvent(event)
    }
}

/** El LiquidToggle de Kyant, usable como una vista normal. */
class LiquidSwitch(context: Context, private val rowColor: Int, private val accent: Int) : LiquidHost(context) {
    private var checked by mutableStateOf(false)
    var onToggle: (() -> Unit)? = null
    val isChecked: Boolean get() = checked

    private val readChecked: () -> Boolean = { checked }
    private val select: (Boolean) -> Unit = { value ->
        if (value != checked) {
            checked = value
            onToggle?.invoke()
        }
    }

    fun set(value: Boolean) {
        checked = value
    }

    @Composable
    override fun Content() {
        val row = Color(rowColor)
        val label = contentDescription?.toString().orEmpty()
        Box(
            Modifier.fillMaxSize().semantics(mergeDescendants = true) {
                contentDescription = label
                toggleableState = ToggleableState(checked)
                onClick { select(!checked); true }
            },
            contentAlignment = Alignment.Center
        ) {
            LiquidToggle(
                selected = readChecked,
                onSelect = select,
                backdrop = rememberCanvasBackdrop { drawRect(row) },
                isLightTheme = Colores.claro,
                accentColor = Color(accent)
            )
        }
    }
}

/** El LiquidSlider de Kyant para la ganancia del micrófono. */
class LiquidGain(
    context: Context,
    private val rowColor: Int,
    private val accent: Int,
    initial: Int,
    private val max: Int,
    private val onChange: (Int) -> Unit
) : LiquidHost(context) {
    private var value by mutableFloatStateOf(initial.toFloat())

    private val readValue: () -> Float = { value }
    private val write: (Float) -> Unit = {
        value = it
        onChange(it.toInt())
    }

    @Composable
    override fun Content() {
        val row = Color(rowColor)
        // El margen deja espacio a la perilla cuando crece en los extremos.
        Box(Modifier.fillMaxWidth().padding(horizontal = 22.dp, vertical = 14.dp)) {
            LiquidSlider(
                value = readValue,
                onValueChange = write,
                valueRange = 0f..max.toFloat(),
                visibilityThreshold = 0.1f,
                backdrop = rememberCanvasBackdrop { drawRect(row) },
                isLightTheme = Colores.claro,
                accentColor = Color(accent)
            )
        }
    }
}
