package studio.techflow.grkit

import android.content.Context
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Recomposer
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.AndroidUiDispatcher
import androidx.compose.ui.platform.ComposeView
import androidx.compose.ui.platform.ViewCompositionStrategy
import androidx.lifecycle.DefaultLifecycleObserver
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.setViewTreeLifecycleOwner
import androidx.lifecycle.setViewTreeViewModelStoreOwner
import androidx.savedstate.setViewTreeSavedStateRegistryOwner
import com.longbridge.nsh.NshComponent
import com.longbridge.nsh.NshComponentContext
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch

/**
 * The composition of the activity's Compose controls. NSH measures a
 * native component before it is in the window, when a ComposeView cannot
 * find the window's recomposer yet: the controls compose with this one,
 * which lives as long as the activity. The activity's owners are set on
 * the view itself, as NSH's views need not sit under its decor view.
 */
class ComposeHost(private val activity: ComponentActivity) {
    private val context = AndroidUiDispatcher.CurrentThread
    private val scope = CoroutineScope(context)
    private val recomposer = Recomposer(context)

    init {
        scope.launch(start = CoroutineStart.UNDISPATCHED) { recomposer.runRecomposeAndApplyChanges() }
        activity.lifecycle.addObserver(object : DefaultLifecycleObserver {
            override fun onDestroy(owner: LifecycleOwner) {
                recomposer.cancel()
                scope.cancel()
            }
        })
    }

    /** A view that shows [content] in the app's Material 3 theme. */
    fun view(context: Context, content: @Composable () -> Unit): ComposeView =
        ComposeView(context).apply {
            setParentCompositionContext(recomposer)
            setViewTreeLifecycleOwner(activity)
            setViewTreeSavedStateRegistryOwner(activity)
            setViewTreeViewModelStoreOwner(activity)
            setViewCompositionStrategy(ViewCompositionStrategy.DisposeOnDetachedFromWindowOrReleasedFromPool)
            setContent { GrkitMaterialTheme(content) }
        }
}

/**
 * Material 3's baseline colors in the system's appearance. The app gives
 * each control its own colors from its theme (`app/theme.json`) as props,
 * so the controls do not take the wallpaper's colors.
 */
@Composable
internal fun GrkitMaterialTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = if (isSystemInDarkTheme()) darkColorScheme() else lightColorScheme(),
        content = content,
    )
}

/**
 * An NSH native component drawn by Compose. Its props are state: a prop
 * the app sets again draws the control again.
 */
internal abstract class ComposeComponent(
    protected val host: NshComponentContext,
    private val compose: ComposeHost,
) : NshComponent {
    private val props = mutableStateMapOf<String, Any?>()
    private val view: View by lazy { compose.view(host.context) { Content() } }

    override fun view(): View = view

    override fun setProp(name: String, value: Any?) {
        props[name] = value
    }

    @Composable
    protected abstract fun Content()

    protected fun prop(name: String): Any? = props[name]

    protected fun string(name: String): String = props[name] as? String ?: ""

    /** A flag that is on unless the app sets it to false. */
    protected fun flag(name: String, default: Boolean): Boolean =
        (props[name] as? Boolean) ?: default

    /** A color of the app's theme, `{"light": "#RRGGBB", "dark": ...}`, in the appearance shown. */
    @Composable
    protected fun color(name: String): Color? {
        val pair = props[name] as? Map<*, *> ?: return null
        val hex = pair[if (isSystemInDarkTheme()) "dark" else "light"] as? String ?: return null
        return parseColor(hex)
    }
}

/** `#RRGGBB` or `#RRGGBBAA` (the core's hex); null when it is neither. */
internal fun parseColor(hex: String): Color? {
    val digits = hex.removePrefix("#")
    if (digits.length != 6 && digits.length != 8) return null
    val rgba = (if (digits.length == 6) digits + "ff" else digits).toLongOrNull(16) ?: return null
    return Color(
        red = ((rgba shr 24) and 0xff).toInt(),
        green = ((rgba shr 16) and 0xff).toInt(),
        blue = ((rgba shr 8) and 0xff).toInt(),
        alpha = (rgba and 0xff).toInt(),
    )
}
