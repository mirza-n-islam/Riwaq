package io.github.mirza_n_islam.riwaq

import android.annotation.SuppressLint
import android.app.Activity
import android.appwidget.AppWidgetManager
import android.content.ClipData
import android.content.ClipboardManager
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.OpenableColumns
import android.view.View
import android.view.WindowInsets
import android.webkit.JavascriptInterface
import android.webkit.RenderProcessGoneDetail
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import org.json.JSONArray
import org.json.JSONObject
import kotlin.concurrent.thread

/** The app's only screen. Every page and picture comes from the app itself, and the page has no way to reach the internet. */
class RiwaqActivity : Activity() {
    private lateinit var web: WebView
    private val store by lazy { Store(applicationContext) }

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        web = WebView(this)
        web.setBackgroundColor(getColor(R.color.night))
        web.isVerticalScrollBarEnabled = false
        web.overScrollMode = View.OVER_SCROLL_NEVER
        with(web.settings) {
            javaScriptEnabled = true
            allowFileAccess = false
            allowContentAccess = false
            blockNetworkLoads = true
            textZoom = (100 * resources.configuration.fontScale.coerceIn(1f, 1.3f)).toInt()
        }
        web.webViewClient = Client()
        web.webChromeClient = Chrome()
        web.addJavascriptInterface(Bridge(), "Phone")
        setContentView(web)
        if (Build.VERSION.SDK_INT >= 30) window.setDecorFitsSystemWindows(false)
        else @Suppress("DEPRECATION") {
            window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_LAYOUT_STABLE or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
        }
        web.setOnApplyWindowInsetsListener { v, i -> insets(i); v.onApplyWindowInsets(i) }
        if (Build.VERSION.SDK_INT >= 33) onBackInvokedDispatcher.registerOnBackInvokedCallback(0) { back() }
        web.loadUrl(HOME)
    }

    private var bars = "0,0,0"
    private fun insets(i: WindowInsets) {
        val d = resources.displayMetrics.density
        bars = if (Build.VERSION.SDK_INT >= 30) {
            val b = i.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
            "${b.top / d},${b.bottom / d},${i.getInsets(WindowInsets.Type.ime()).bottom / d}"
        } else @Suppress("DEPRECATION") "${i.systemWindowInsetTop / d},${i.systemWindowInsetBottom / d},0"
        js("window.RIWAQ_BARS&&RIWAQ_BARS($bars)")
    }

    private fun js(code: String) = runOnUiThread { web.evaluateJavascript(code, null) }

    override fun onResume() {
        super.onResume()
        js("window.RIWAQ_HOST&&RIWAQ_HOST.resume&&RIWAQ_HOST.resume()")
    }

    private fun back() = web.evaluateJavascript("!!(window.RIWAQ&&RIWAQ.back())") { if (it != "true") moveTaskToBack(true) }

    @SuppressLint("GestureBackNavigation") // Android 13 and later use the callback registered above
    @Deprecated("Used below Android 13")
    override fun onBackPressed() = back()

    override fun onDestroy() {
        web.destroy()
        super.onDestroy()
    }

    /** Serves the interface and the pictures from inside the app, and nothing else. */
    private inner class Client : WebViewClient() {
        override fun shouldOverrideUrlLoading(v: WebView, r: WebResourceRequest) = true

        override fun onPageFinished(v: WebView, url: String) = js("window.RIWAQ_BARS&&RIWAQ_BARS($bars)")

        /** Android may stop the page to free memory. Start it again instead of closing the app. */
        override fun onRenderProcessGone(v: WebView, d: RenderProcessGoneDetail): Boolean {
            if (!isDestroyed) recreate()
            return true
        }

        override fun shouldInterceptRequest(v: WebView, r: WebResourceRequest): WebResourceResponse {
            val path = r.url.pathSegments
            val file = path.lastOrNull().orEmpty()
            val body = if (r.url.host != "riwaq.local" || ".." in path) null else when (path.firstOrNull()) {
                "ui" -> runCatching { assets.open(path.joinToString("/")) }.getOrNull()
                "lib" -> PIC.matchEntire(file)?.let { store.open(it.groupValues[1], it.groupValues[2]) }
                else -> null
            }
            val type = when (file.substringAfterLast('.')) { "html" -> "text/html"; "js" -> "text/javascript"; "css" -> "text/css"; "jpg" -> "image/jpeg"; "woff2" -> "font/woff2"; else -> "text/plain" }
            return if (body == null) WebResourceResponse(type, "utf-8", 404, "Not found", emptyMap(), "".byteInputStream())
            else WebResourceResponse(type, if (type.startsWith("text")) "utf-8" else null, body)
        }
    }

    private inner class Chrome : WebChromeClient() {
        override fun onShowFileChooser(v: WebView, done: ValueCallback<Array<Uri>>, p: FileChooserParams): Boolean {
            done.onReceiveValue(null) // the picture is copied by the app, so the page never needs the file itself
            val pick = if (Build.VERSION.SDK_INT >= 33) Intent(android.provider.MediaStore.ACTION_PICK_IMAGES)
            else Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            @Suppress("DEPRECATION")
            runCatching { startActivityForResult(pick.setType("image/*"), PICK) }.onFailure { say("No app on this phone can open pictures.") }
            return true
        }
    }

    private fun say(m: String) = js("RIWAQ.say(${JSONObject.quote(m)})")

    @Deprecated("The replacement needs a library this app does not use")
    override fun onActivityResult(code: Int, result: Int, data: Intent?) {
        val uri = data?.data ?: return
        if (code != PICK || result != RESULT_OK) return
        thread {
            runCatching {
                val name = contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { if (it.moveToFirst()) it.getString(0) else null }
                Screen.import(applicationContext, uri, name.orEmpty())
            }.onSuccess { js("RIWAQ_HOST.added($it)") }.onFailure { say("This picture could not be opened.") }
        }
    }

    /** The weather as the page shows it, or null when there is none for this city. */
    private fun weather() = store.weather?.takeIf { it.shows(store.wish, System.currentTimeMillis() / 1000) }
        ?.let { JSONObject(it.json.toString()).put("words", it.words).put("city", store.wish.city) }

    /** What the interface may ask for. */
    private inner class Bridge {
        @JavascriptInterface
        fun boot(): String = JSONObject().put("ui", store.ui?.let(::JSONObject) ?: JSONObject.NULL).put("own", store.own).put("sky", weather() ?: JSONObject.NULL).put("placed", Widget.ids(this@RiwaqActivity).isNotEmpty())
            .put("h12", !android.text.format.DateFormat.is24HourFormat(this@RiwaqActivity)).put("canSave", Build.VERSION.SDK_INT >= 29).put("tall", Screen.size(this@RiwaqActivity).let { (w, h) -> h.toDouble() / w }).put("version", packageManager.getPackageInfo(packageName, 0).versionName).toString()

        @JavascriptInterface
        fun facts(adjust: Int, lat: Double, lon: Double, zone: String): String {
            val now = Wish(JSONObject().put("zone", zone)).now()
            val day = now.toLocalDate()
            val h = Hijri.of(day, adjust)
            val (left, year) = Hijri.toRamadan(day, adjust)
            val pr = JSONArray()
            Prayer.times(day, lat, lon, now.offset.totalSeconds / 60).forEachIndexed { i, t -> if (t != null) pr.put(JSONArray(listOf(Prayer.NAMES[i], hhmm(t)))) }
            return JSONObject().put("date", longDate(day)).put("hd", h.day).put("month", h.name).put("year", h.year).put("ram", left).put("ramy", year).put("pr", pr)
                .put("fast", JSONArray(listOf(day, day.plusDays(1)).mapNotNull { d -> Prayer.fast(d, lat, lon, now.offset.totalSeconds / 60)?.let { (a, b) -> JSONArray(listOf(hhmm(a), hhmm(b))) } }))
                .put("occ", Hijri.occasion(day, adjust)?.let { (k, n) -> JSONArray(listOf(k, n)) } ?: JSONObject.NULL)
                .put("mo", JSONArray(Prayer.moments(day, lat, lon, now.offset.totalSeconds / 60).map { (k, t) -> JSONArray(listOf(k, hhmm(t))) })).toString()
        }

        @JavascriptInterface
        fun save(ui: String, wish: String) {
            store.ui = ui
            val before = store.wish
            store.wish = Wish(JSONObject(wish))
            if (before.json.toString() == store.wish.json.toString()) return
            thread {
                runCatching { Refresh.change(applicationContext) }.onFailure { say("The wallpaper could not be changed. ${it.message.orEmpty()}") }
            }
            Widget.redraw(applicationContext)
            Refresh.plan(applicationContext)
            sky()
        }

        /** Gets the weather when the widget shows it, then tells the page. */
        @JavascriptInterface
        fun sky() {
            if (!Weather.wanted(store.wish)) return
            thread {
                val ok = Weather.update(applicationContext)
                Widget.redraw(applicationContext)
                Refresh.plan(applicationContext)
                js("window.RIWAQ_HOST&&RIWAQ_HOST.weather(${weather() ?: if (ok) "null" else "{\"error\":true}"})")
            }
        }

        @JavascriptInterface
        fun apply(id: String, target: String, pan: Int, done: String) {
            thread {
                runCatching { Screen.apply(applicationContext, id, target, pan) }
                    .onSuccess { js("RIWAQ.done(${JSONObject.quote(done)})") }
                    .onFailure { say("The wallpaper could not be changed. ${it.message.orEmpty()}") }
            }
        }

        /** Keeps a photo that was moved, darkened or softened on the page. The original stays as it is. */
        @JavascriptInterface
        fun addPhoto(jpeg: String, title: String) {
            thread {
                runCatching { Screen.keep(applicationContext, android.util.Base64.decode(jpeg, android.util.Base64.DEFAULT), title) }
                    .onSuccess { js("RIWAQ_HOST.added($it)") }.onFailure { say("The photo could not be saved.") }
            }
        }

        /** Saves to the gallery. [verse] is empty for the picture alone. */
        @JavascriptInterface
        fun download(id: String, title: String, verse: String) {
            if (Build.VERSION.SDK_INT < 29) return
            thread {
                runCatching { Screen.save(applicationContext, id, title, if (verse.isEmpty()) null else JSONObject(verse)) }
                    .onSuccess { say("Saved to your gallery, in the Riwaq album") }
                    .onFailure { say("It could not be saved. ${it.message.orEmpty()}") }
            }
        }

        @JavascriptInterface
        fun copy(text: String) = runOnUiThread { getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("Riwaq", text)) }

        /** Riwaq's own pages and the source of the weather open in the person's browser. */
        @JavascriptInterface
        fun link(url: String) {
            if (url != WEATHER && url != REPO && !url.startsWith("$REPO/")) return
            runCatching { startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url))) }.onFailure { say("No browser was found.") }
        }

        /** Chooses which of the app's icons the launcher shows. */
        @JavascriptInterface
        fun icon(n: Int) {
            if (n !in 1..ICONS) return
            val name = { i: Int -> ComponentName(packageName, if (i == 1) "$PACKAGE.MainActivity" else "$PACKAGE.Icon$i") }
            // the new one first, so there is never a moment without an icon
            for (i in listOf(n) + (1..ICONS).filter { it != n }) {
                packageManager.setComponentEnabledSetting(name(i), if (i == n) PackageManager.COMPONENT_ENABLED_STATE_ENABLED else PackageManager.COMPONENT_ENABLED_STATE_DISABLED, PackageManager.DONT_KILL_APP)
            }
        }

        @JavascriptInterface
        fun removeOwn(id: String) = store.removeOwn(id)

        @JavascriptInterface
        fun placed() = Widget.ids(this@RiwaqActivity).isNotEmpty()

        @JavascriptInterface
        fun pin() {
            val m = getSystemService(AppWidgetManager::class.java)
            if (m.isRequestPinAppWidgetSupported) m.requestPinAppWidget(ComponentName(this@RiwaqActivity, Widget::class.java), null, null)
            else say("Hold an empty spot on your home screen, then choose Widgets and Riwaq.")
        }

        /** Dark or light icons in the bars, to suit the theme. */
        @JavascriptInterface
        fun look(dark: Boolean) = runOnUiThread {
            if (Build.VERSION.SDK_INT >= 30) {
                val f = android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or android.view.WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
                window.insetsController?.setSystemBarsAppearance(if (dark) 0 else f, f)
            } else @Suppress("DEPRECATION") {
                val f = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR or View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
                val v = window.decorView
                v.systemUiVisibility = if (dark) v.systemUiVisibility and f.inv() else v.systemUiVisibility or f
            }
            window.statusBarColor = Color.TRANSPARENT
        }
    }

    companion object {
        private const val HOME = "https://riwaq.local/ui/index.html"
        private const val PICK = 7
        private const val ICONS = 7
        private const val PACKAGE = "io.github.mirza_n_islam.riwaq"
        private const val WEATHER = "https://open-meteo.com/"
        private const val REPO = "https://github.com/mirza-n-islam/riwaq"
        private val PIC = Regex("([a-z0-9_]+)-([pt])\\.jpg")
    }
}
