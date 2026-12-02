package studio.techflow.grkit

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.material3.Button
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.unit.Dp
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.LocalMinimumInteractiveComponentSize
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.longbridge.nsh.NshComponentContext
import com.longbridge.nsh.NshView
import kotlinx.coroutines.delay

/**
 * The Material 3 controls that the app shows as native components
 * (`app/src/ui/material.rs`). Each takes its colors from the app as props.
 */
internal object MaterialComponents {
    @JvmStatic
    fun register(view: NshView, compose: ComposeHost) {
        view.registerComponent("grkit/button") { ButtonComponent(it, compose) }
        view.registerComponent("grkit/icon-button") { IconButtonComponent(it, compose) }
        view.registerComponent("grkit/text-button") { TextButtonComponent(it, compose) }
        view.registerComponent("grkit/activity") { ActivityComponent(it, compose) }
        view.registerComponent("grkit/switch") { SwitchComponent(it, compose) }
        view.registerComponent("grkit/segmented") { SegmentedComponent(it, compose) }
    }
}

/**
 * Material 3's button in the app's sizes: `filled`, the main action;
 * `tonal`, an action in a row or a card; `text`, a link. Props: `title`;
 * `label`, what a screen reader says; `variant`; `height`, the button's in
 * dp (the view may be taller, up to the touch target), across the view,
 * which the app makes as wide as the button; `padding`, beside the title;
 * `container` and `content`, its colors; `enabled`; `loading`, the action
 * runs: a spinner takes the title's place after a moment, the button keeps
 * its width and takes no press; `trailing`, `trailingViewport` and
 * `trailingSize`, a stroked icon after the title. A press emits `press`.
 */
private class ButtonComponent(host: NshComponentContext, compose: ComposeHost) :
    ComposeComponent(host, compose) {
    @Composable
    override fun Content() {
        val height = ((prop("height") as? Number)?.toFloat() ?: 40f).dp
        val content = color("content") ?: Color.Unspecified
        val container = color("container") ?: Color.Transparent
        val enabled = flag("enabled", true)
        val loading = flag("loading", false)
        // The app dims a disabled button as a whole; a running one keeps its colors.
        val colors = ButtonDefaults.buttonColors(
            containerColor = container,
            contentColor = content,
            disabledContainerColor = container,
            disabledContentColor = content,
        )
        // The app sizes the view: as wide as the button, and as tall as the touch target.
        val modifier = Modifier
            .height(height)
            .fillMaxWidth()
            .alpha(if (enabled || loading) 1f else 0.4f)
        val padding = PaddingValues(horizontal = ((prop("padding") as? Number)?.toFloat() ?: 16f).dp)
        val press = { host.emit("press", null) }
        val title: @Composable RowScope.() -> Unit = { Title(height, content, loading) }
        val button = @Composable {
            when (string("variant")) {
                "tonal" -> FilledTonalButton(press, modifier, enabled && !loading, colors = colors, contentPadding = padding, content = title)
                "text" -> TextButton(press, modifier, enabled && !loading, colors = colors, contentPadding = padding, content = title)
                else -> Button(press, modifier, enabled && !loading, colors = colors, contentPadding = padding, content = title)
            }
        }
        CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides 0.dp) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { button() }
        }
    }

    @Composable
    private fun RowScope.Title(height: Dp, content: Color, loading: Boolean) {
        val spinning = shownAfterDelay(loading)
        val label = string("label").ifEmpty { string("title") }
        Box(contentAlignment = Alignment.Center) {
            Text(
                string("title"),
                modifier = Modifier.alpha(if (spinning) 0f else 1f).semantics { contentDescription = label },
                // A title a little wider than the app measured takes some of the padding.
                overflow = TextOverflow.Visible,
                softWrap = false,
                style = if (height >= 44.dp) MaterialTheme.typography.titleMedium else MaterialTheme.typography.labelLarge,
                maxLines = 1,
            )
            if (spinning) CircularProgressIndicator(Modifier.size(18.dp), color = content, strokeWidth = 2.dp)
        }
        val trailing = string("trailing")
        if (trailing.isNotEmpty()) {
            val viewport = (prop("trailingViewport") as? Number)?.toFloat() ?: 24f
            val size = ((prop("trailingSize") as? Number)?.toFloat() ?: 18f).dp
            Box(Modifier.width(6.dp))
            Icon(strokedIcon(trailing, viewport), contentDescription = null, modifier = Modifier.size(size))
        }
    }
}

/**
 * An icon button: Material 3's standard one in a header, or with `photo` a
 * filled tonal one that reads over a photo (a white container and a dark
 * icon in either appearance, as the photo's own buttons). Props: `path`,
 * the stroked 24-point icon as SVG path data; `label`, what a screen
 * reader says; `enabled`; `photo`; `color`, the icon's. A press emits `press`.
 */
private class IconButtonComponent(host: NshComponentContext, compose: ComposeHost) :
    ComposeComponent(host, compose) {
    @Composable
    override fun Content() {
        val icon = @Composable { Icon(strokedIcon(string("path")), contentDescription = string("label")) }
        val press = { host.emit("press", null) }
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            if (flag("photo", false)) {
                FilledTonalIconButton(
                    onClick = press,
                    modifier = Modifier.shadow(4.dp, CircleShape),
                    colors = IconButtonDefaults.filledTonalIconButtonColors(
                        containerColor = Color.White.copy(alpha = 0.85f),
                        contentColor = Color(0xFF1C1C1E),
                    ),
                    content = icon,
                )
            } else {
                val content = color("color") ?: Color.Unspecified
                IconButton(
                    onClick = press,
                    enabled = flag("enabled", true),
                    colors = IconButtonDefaults.iconButtonColors(
                        contentColor = content,
                        disabledContentColor = content.copy(alpha = 0.38f),
                    ),
                    content = icon,
                )
            }
        }
    }
}

/**
 * Material 3's text button, such as Edit or Save in a header, across the
 * view, which the app makes as wide as the button. Props: `title`; `enabled`; `busy`, the action runs: a spinner
 * shows before the dimmed title after a moment, and it takes no press;
 * `color`, the title's. A press emits `press`.
 */
private class TextButtonComponent(host: NshComponentContext, compose: ComposeHost) :
    ComposeComponent(host, compose) {
    @Composable
    override fun Content() {
        val color = color("color") ?: Color.Unspecified
        val busy = flag("busy", false)
        Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            TextButton(
                onClick = { host.emit("press", null) },
                modifier = Modifier.fillMaxWidth(),
                enabled = flag("enabled", true) && !busy,
                colors = ButtonDefaults.textButtonColors(
                    contentColor = color,
                    disabledContentColor = color.copy(alpha = 0.38f),
                ),
            ) {
                if (busy) {
                    Box(Modifier.size(16.dp).alpha(if (shownAfterDelay(true)) 1f else 0f)) {
                        CircularProgressIndicator(Modifier.fillMaxSize(), color = color, strokeWidth = 2.dp)
                    }
                    Box(Modifier.size(8.dp))
                }
                Text(string("title"), maxLines = 1, overflow = TextOverflow.Visible, softWrap = false)
            }
        }
    }
}

/**
 * Material 3's indeterminate circular progress indicator, as large as the
 * app makes it. Props `light` and `dark`: its color in each appearance.
 */
private class ActivityComponent(host: NshComponentContext, compose: ComposeHost) :
    ComposeComponent(host, compose) {
    @Composable
    override fun Content() {
        val dark = androidx.compose.foundation.isSystemInDarkTheme()
        val color = parseColor(string(if (dark) "dark" else "light")) ?: Color.Unspecified
        BoxWithConstraints(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            // Material's 4 dp stroke is for a 48 dp indicator: the app's are 16 to 24.
            val stroke = (minOf(maxWidth, maxHeight) / 10).coerceIn(2.dp, 4.dp)
            CircularProgressIndicator(
                Modifier.fillMaxSize(),
                color = color,
                strokeWidth = stroke,
                trackColor = Color.Transparent,
                strokeCap = StrokeCap.Round,
            )
        }
    }
}

/**
 * Material 3's switch. The app owns the value: the user's flip shows at
 * once and is reported as `change` with the value it asks for; `checked`
 * is the app's value, and `revision`, bumped after the app has heard a
 * flip, shows it again, so a flip the app turned down moves back. Props
 * also `disabled`, `accessibilityLabel`; `color`, the track's while on;
 * `offColor`, the thumb's and the outline's while off; `offTrack`.
 */
private class SwitchComponent(host: NshComponentContext, compose: ComposeHost) :
    ComposeComponent(host, compose) {
    private val shown = mutableStateOf(false)

    override fun setProp(name: String, value: Any?) {
        super.setProp(name, value)
        if (name == "checked" || name == "revision") shown.value = prop("checked") == true
    }

    @Composable
    override fun Content() {
        val on = color("color") ?: Color.Unspecified
        // The thumb on it: light on a dark track, dark on a light one.
        val thumb = if (on != Color.Unspecified && on.luminance() > 0.5f) Color(0xFF1C1C1E) else Color.White
        val off = color("offColor") ?: Color.Unspecified
        val label = string("accessibilityLabel")
        // The app sizes it as Material's track; the row around it takes the touch.
        CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides 0.dp) {
            // One node for TalkBack: the label with the switch's state.
            Box(
                Modifier.fillMaxSize().semantics(mergeDescendants = true) { contentDescription = label },
                contentAlignment = Alignment.Center,
            ) {
                Switch(
                    checked = shown.value,
                    onCheckedChange = {
                        shown.value = it
                        host.emit("change", it)
                    },
                    enabled = prop("disabled") != true,
                    colors = SwitchDefaults.colors(
                        checkedTrackColor = on,
                        checkedThumbColor = thumb,
                        uncheckedThumbColor = off,
                        uncheckedBorderColor = off,
                        uncheckedTrackColor = color("offTrack") ?: Color.Unspecified,
                    ),
                )
            }
        }
    }
}

/**
 * Material 3's single-choice segmented button, as wide as the app makes
 * it. Props: `items`, the segments' titles; `selected`, the index of the
 * selected one (none when out of range); `selectedColor`, its container;
 * `color`, the titles'; `border`. A press emits `change` with the index.
 */
private class SegmentedComponent(host: NshComponentContext, compose: ComposeHost) :
    ComposeComponent(host, compose) {
    @Composable
    override fun Content() {
        val items = (prop("items") as? List<*>)?.map { it as? String ?: "" } ?: emptyList()
        val selected = (prop("selected") as? Number)?.toInt() ?: -1
        val content = color("color") ?: Color.Unspecified
        val border = color("border") ?: Color.Unspecified
        val colors = SegmentedButtonDefaults.colors(
            activeContainerColor = color("selectedColor") ?: Color.Unspecified,
            activeContentColor = content,
            inactiveContentColor = content,
            activeBorderColor = border,
            inactiveBorderColor = border,
        )
        CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides 0.dp) {
            SingleChoiceSegmentedButtonRow(Modifier.fillMaxSize()) {
                items.forEachIndexed { index, title ->
                    SegmentedButton(
                        selected = index == selected,
                        onClick = { host.emit("change", index) },
                        shape = SegmentedButtonDefaults.itemShape(index, items.size),
                        colors = colors,
                        label = { Text(title, maxLines = 1, overflow = TextOverflow.Ellipsis) },
                    )
                }
            }
        }
    }
}

/** As the app's spinners: true once `active` has lasted a moment, so a fast action does not flash one. */
@Composable
private fun shownAfterDelay(active: Boolean): Boolean {
    var shown by remember(active) { mutableStateOf(false) }
    LaunchedEffect(active) {
        if (active) {
            delay(SPINNER_DELAY_MS)
            shown = true
        }
    }
    return active && shown
}

private const val SPINNER_DELAY_MS = 180L

/** An icon drawn as a 1.8-unit stroke on a `viewport`-unit square, tinted by [Icon]. */
private fun strokedIcon(path: String, viewport: Float = 24f): ImageVector =
    ImageVector.Builder(
        defaultWidth = 24.dp,
        defaultHeight = 24.dp,
        viewportWidth = viewport,
        viewportHeight = viewport,
    ).addPath(
        pathData = addPathNodes(path),
        stroke = SolidColor(Color.Black),
        strokeLineWidth = 1.8f,
        strokeLineCap = StrokeCap.Round,
        strokeLineJoin = StrokeJoin.Round,
    ).build()
