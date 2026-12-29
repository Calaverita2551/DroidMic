// Selector con pastilla de vidrio para DroidMic.
// Usa AndroidLiquidGlass de Kyant (Apache 2.0) para el efecto de lente.
package com.droidmic.liquid

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.clipPath
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.changedToUpIgnoreConsumed
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kyant.backdrop.backdrops.layerBackdrop
import com.kyant.backdrop.backdrops.rememberLayerBackdrop
import com.kyant.backdrop.drawBackdrop
import com.kyant.backdrop.effects.lens
import com.kyant.backdrop.highlight.Highlight
import com.kyant.backdrop.shadow.InnerShadow
import com.kyant.shapes.Capsule
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlin.math.abs

private val Height = 56.dp
private val Inset = 4.dp

/**
 * En reposo, la pastilla es de color sólido con texto blanco. Al tocarla se vuelve
 * vidrio y refracta el panel y las etiquetas que tiene debajo.
 * La pastilla nunca crece más que el margen [Inset], así que no se sale del panel.
 */
@Composable
fun LiquidSegmented(
    options: List<String>,
    selectedIndex: () -> Int,
    onSelect: (Int) -> Unit,
    accentColor: Color,
    containerColor: Color,
    textColor: Color,
    modifier: Modifier = Modifier
) {
    val count = options.size
    val scope = rememberCoroutineScope()
    val position = remember { Animatable(selectedIndex().toFloat()) }
    val press = remember { Animatable(0f) }
    val panel = rememberLayerBackdrop()
    val move = remember { spring<Float>(dampingRatio = 0.85f, stiffness = 380f) }
    val fade = remember { spring<Float>(dampingRatio = 1f, stiffness = 600f) }

    // Lleva la pastilla a una opción y después la devuelve a color sólido.
    fun settle(target: Int, glass: Boolean) {
        scope.launch {
            if (glass) launch { press.animateTo(1f, fade) }
            position.animateTo(target.toFloat(), move)
            press.animateTo(0f, fade)
        }
    }

    BoxWithConstraints(
        modifier
            .height(Height)
            .pointerInput(count) {
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    val inset = Inset.toPx()
                    val slot = (size.width - inset * 2) / count
                    // Una pequeña espera: al desplazar la lista no debe parpadear.
                    val pressing: Job = scope.launch {
                        delay(60)
                        press.animateTo(1f, fade)
                    }
                    var dragging = false
                    var finished = false
                    var x = down.position.x
                    while (true) {
                        val event = awaitPointerEvent()
                        val change = event.changes.firstOrNull { it.id == down.id } ?: break
                        if (change.isConsumed) break // la lista se quedó con el gesto
                        x = change.position.x
                        if (change.changedToUpIgnoreConsumed()) {
                            change.consume()
                            finished = true
                            break
                        }
                        val dx = abs(x - down.position.x)
                        val dy = abs(change.position.y - down.position.y)
                        if (!dragging && dx > viewConfiguration.touchSlop && dx > dy) dragging = true
                        if (dragging) {
                            change.consume()
                            val value = ((x - inset) / slot - 0.5f).coerceIn(0f, (count - 1).toFloat())
                            scope.launch { position.snapTo(value) }
                        }
                    }
                    pressing.cancel()
                    if (finished) {
                        val target = ((x - inset) / slot).toInt().coerceIn(0, count - 1)
                        settle(target, glass = true)
                        onSelect(target)
                    } else {
                        settle(selectedIndex(), glass = false)
                    }
                }
            }
    ) {
        val density = LocalDensity.current
        val slot = (maxWidth - Inset * 2) / count
        val slotPx = with(density) { slot.toPx() }

        // Panel y etiquetas oscuras: es lo que la pastilla refracta.
        Box(
            Modifier
                .fillMaxSize()
                .layerBackdrop(panel)
                .background(containerColor, Capsule())
        ) {
            Labels(options, textColor) { index ->
                Modifier.semantics(mergeDescendants = true) {
                    role = Role.Tab
                    selected = selectedIndex() == index
                    onClick {
                        settle(index, glass = false)
                        onSelect(index)
                        true
                    }
                }
            }
        }

        // La pastilla.
        Box(
            Modifier
                .padding(Inset)
                .graphicsLayer { translationX = position.value * slotPx }
                .drawBackdrop(
                    backdrop = panel,
                    shape = { Capsule() },
                    effects = {
                        val p = press.value.coerceIn(0f, 1f)
                        lens(8.dp.toPx() * p, 12.dp.toPx() * p)
                    },
                    highlight = { Highlight.Default.copy(alpha = press.value.coerceIn(0f, 1f)) },
                    shadow = null,
                    innerShadow = {
                        val p = press.value.coerceIn(0f, 1f)
                        InnerShadow(radius = 8.dp * p, alpha = p)
                    },
                    layerBlock = {
                        // Crece 3 dp por lado como máximo.
                        val grow = 6.dp.toPx() * press.value.coerceIn(0f, 1f)
                        scaleX = 1f + grow / size.width
                        scaleY = 1f + grow / size.height
                    },
                    onDrawSurface = {
                        val p = press.value.coerceIn(0f, 1f)
                        drawRect(accentColor, alpha = 1f - 0.86f * p)
                    }
                )
                .width(slot)
                .fillMaxHeight()
        )

        // Etiquetas blancas, recortadas a la pastilla: el texto cambia de color al pasar.
        Box(
            Modifier
                .fillMaxSize()
                .clearAndSetSemantics {}
                .graphicsLayer { alpha = 1f - press.value.coerceIn(0f, 1f) }
                .drawWithContent {
                    val inset = Inset.toPx()
                    val half = 3.dp.toPx() * press.value.coerceIn(0f, 1f)
                    val left = inset + position.value * slotPx - half
                    val top = inset - half
                    val bottom = size.height - inset + half
                    val pill = Path().apply {
                        addRoundRect(
                            RoundRect(
                                left, top, left + slotPx + half * 2, bottom,
                                CornerRadius((bottom - top) / 2f)
                            )
                        )
                    }
                    clipPath(pill) { this@drawWithContent.drawContent() }
                }
        ) {
            Labels(options, Color.White) { Modifier }
        }
    }
}

@Composable
private fun Labels(options: List<String>, color: Color, item: (Int) -> Modifier) {
    Row(
        Modifier.fillMaxSize().padding(horizontal = Inset),
        verticalAlignment = Alignment.CenterVertically
    ) {
        options.forEachIndexed { index, name ->
            Box(
                item(index).weight(1f).fillMaxHeight(),
                contentAlignment = Alignment.Center
            ) {
                BasicText(name, style = TextStyle(color = color, fontSize = 15.sp, fontWeight = FontWeight.Bold))
            }
        }
    }
}
