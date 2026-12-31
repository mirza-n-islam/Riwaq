package io.github.mirza_n_islam.riwaq

import android.app.AlarmManager
import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Typeface
import android.os.Bundle
import android.text.Layout
import android.text.SpannableString
import android.text.Spanned
import android.text.StaticLayout
import android.text.format.DateFormat
import android.text.style.RelativeSizeSpan
import android.text.style.TypefaceSpan
import android.text.TextPaint
import android.util.Log
import android.view.View
import android.widget.RemoteViews
import java.time.ZonedDateTime
import kotlin.concurrent.thread
import kotlin.math.ceil

/** The home screen widget. The clock is drawn by Android itself, so it costs nothing between changes. */
class Widget : AppWidgetProvider() {
    override fun onUpdate(c: Context, m: AppWidgetManager, ids: IntArray) {
        draw(c, m, ids)
        Refresh.plan(c)
    }

    override fun onAppWidgetOptionsChanged(c: Context, m: AppWidgetManager, id: Int, o: Bundle) = draw(c, m, intArrayOf(id))

    companion object {
        fun ids(c: Context): IntArray = AppWidgetManager.getInstance(c).getAppWidgetIds(ComponentName(c, Widget::class.java))

        fun redraw(c: Context) = draw(c, AppWidgetManager.getInstance(c), ids(c))

        private fun draw(c: Context, m: AppWidgetManager, ids: IntArray) {
            val wish = Store(c).wish
            for (id in ids) {
                val o = m.getAppWidgetOptions(id)
                val d = c.resources.displayMetrics.density
                val w = o.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH, 250).coerceIn(120, 600) - 24
                val h = o.getInt(AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT, 200).coerceIn(48, 700) - 24
                m.updateAppWidget(id, views(c, wish, (w * d).toInt(), (h * d).toInt(), wish.now()))
            }
        }

        fun views(c: Context, wish: Wish, w: Int, h: Int, now: ZonedDateTime): RemoteViews {
            val v = RemoteViews(c.packageName, R.layout.widget)
            val d = c.resources.displayMetrics.density
            val k = wish.kinds(now.toLocalDate())
            val dhikr = "dhikr" in k
            val clock = "clock" in k && h > 90 * d
            v.setViewVisibility(R.id.clock, if (clock) View.VISIBLE else View.GONE)
            v.setTextColor(R.id.clock, wish.ink("clock"))
            v.setTextColor(R.id.dhikr, wish.ink("dhikr"))
            v.setString(R.id.clock, "setTimeZone", now.zone.id)
            wish.hour12?.let { twelve ->
                val f = SpannableString(if (twelve) "h:mm a" else "HH:mm")
                if (twelve) f.setSpan(RelativeSizeSpan(.45f), 4, 6, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                if (wish.font in listOf("sans", "figtree")) f.setSpan(TypefaceSpan("sans-serif"), 0, f.length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                // the same for both, so the phone's own setting has no say
                v.setCharSequence(R.id.clock, "setFormat12Hour", f)
                v.setCharSequence(R.id.clock, "setFormat24Hour", f)
            }
            v.setViewVisibility(R.id.dhikr, if (dhikr) View.VISIBLE else View.GONE)
            val words = wish.dhikrWords
            val said = wish.dhikrWord
            val under = listOf(listOf("en" to said.en, "me" to said.meaning), listOf("bn" to said.bn, "mb" to said.meaningBn))
                .map { l -> l.filter { it.first in words }.joinToString("  ·  ") { it.second } }.filter { it.isNotEmpty() }
            val n = "${wish.dhikr} of ${said.times}"
            val long = said.ar.length > 40
            // a long one gets lines of its own, and only its name where the widget is too small for all of it
            val whole = (if ("ar" in words) (if (long) listOf(n, said.ar) else listOf("${said.ar}   $n")) else listOf(n)) + under
            val paint = TextPaint().apply { textSize = 16 * c.resources.displayMetrics.scaledDensity }
            val lines = { l: List<String> -> l.sumOf { ceil(paint.measureText(it) / (w - 32 * d)).toInt().coerceAtLeast(1) } }
            val said1 = if ((lines(whole) * 24 + 28) * d <= h - (if (clock) 58 * d else 0f)) whole else listOf(n, said.short)
            v.setTextViewText(R.id.dhikr, said1.joinToString("\n"))
            val room = h - (if (clock) 58 * d else 0f).toInt() - (if (dhikr) (28 + 21 * lines(said1)) * d else 0f).toInt()
            v.setInt(R.id.root, "setBackgroundResource", when (wish.back) { in 0..15 -> R.drawable.widget_clear; in 16..42 -> R.drawable.widget_light; in 43..70 -> R.drawable.widget_back; else -> R.drawable.widget_solid })
            val text = Words(c, wish, now).draw(w, room)
            v.setViewVisibility(R.id.text, if (text == null) View.GONE else View.VISIBLE)
            if (text != null) {
                v.setImageViewBitmap(R.id.text, text.first)
                v.setContentDescription(R.id.text, text.second)
            }
            val f = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
            v.setOnClickPendingIntent(R.id.root, PendingIntent.getActivity(c, 0, Intent(c, RiwaqActivity::class.java), f))
            v.setOnClickPendingIntent(R.id.dhikr, PendingIntent.getBroadcast(c, 1, Intent(c, Refresh::class.java).setAction(Refresh.COUNT), f))
            return v
        }
    }
}

/** Sets the widget's words as a picture, because a widget cannot use Riwaq's Quran typeface by itself. */
class Words(private val c: Context, private val wish: Wish, private val now: ZonedDateTime) {
    private class Line(val text: String, val font: String, val size: Float, val spacing: Float = 1f, val gap: Float = 0f, val quiet: Boolean = false, var ink: Int = 0)

    /** The faces for plain words and for the strong lines, as chosen in Appearance. */
    private val plain get() = when (wish.font) { "serif" -> PLAYFAIR; "garamond" -> GARAMOND; "figtree" -> FIGTREE; else -> INTER }
    private val strong get() = when (wish.font) { "garamond" -> GARAMOND; "sans" -> INTER; "figtree" -> FIGTREE_STRONG; else -> PLAYFAIR }
    private val bangla get() = when (wish.banglaFont) { "hind" -> "HindSiliguri-Regular"; "noto" -> "NotoSerifBengali-Regular"; else -> BANGLA }
    private fun arabic(quran: Boolean) = if (wish.arabicFont == "scheherazade") "ScheherazadeNew-Regular" else if (quran) QURAN else ARABIC

    private fun lines(): List<Line> = wish.kinds(now.toLocalDate()).flatMap { k -> lines(k).onEach { it.ink = wish.ink(k) } }

    private fun lines(k: String): List<Line> {
        val out = ArrayList<Line>()
        val day = now.toLocalDate()
        val time = { t: Int -> clock(t, wish.hour12 ?: !DateFormat.is24HourFormat(c)) }
        when (k) {
            "clock" -> out += Line(longDate(day), plain, 13f)
            "hijri" -> out += Line(Hijri.of(day, wish.adjust).label, strong, 16f, gap = 4f)
            "verse" -> wish.text(now)?.let {
                val quran = it.optString("k") != "Hadith"
                val ar = it.getString("ar")
                out += Line(ar, arabic(quran), if (ar.length > 150) 15f else if (ar.length > 80) 18f else 22f, 1.15f, 8f)
                if (wish.translation) it.getString("en").let { t ->
                    val bn = t.any { x -> x in '\u0980'..'\u09FF' }
                    out += Line(t, if (bn) bangla else plain, if (bn) 13.5f else 12.5f, 1.15f, 4f)
                }
                out += Line(it.optString("lab", it.getString("ref")), plain, 11f, gap = 3f)
            }
            "prayer" -> wish.nextPrayer(now)?.let { (n, t) ->
                if (wish.allPrayers) wish.prayers(now).forEachIndexed { i, at ->
                    val next = Prayer.NAMES[i] == n
                    if (at != null) out += Line("${Prayer.NAMES[i]}  ${time(at)}", if (next) strong else plain, if (next) 15f else 13f, gap = if (out.isEmpty()) 7f else 2f, quiet = !next)
                } else out += Line("$n ${time(t)}", strong, 17f, gap = 7f)
            }
            "fasting" -> wish.fasting(now)?.let { (sehri, iftar, tomorrow) ->
                out += Line("Sehri ends ${time(sehri)}", strong, 16f, gap = 7f)
                out += Line("Iftar ${time(iftar)}", strong, 16f, gap = 2f)
                out += Line(if (tomorrow) "Tomorrow" else "Today", plain, 11f, gap = 2f)
            }
            "ramadan" -> Hijri.toRamadan(day, wish.adjust).let { (n, y) ->
                out += Line(if (n == 0) "Ramadan $y" else if (n == 1) "1 day to Ramadan $y" else "$n days to Ramadan $y", plain, 13f, gap = 6f)
            }
            "weather" -> Store(c).weather?.takeIf { it.shows(wish, now.toEpochSecond()) }?.let {
                val f = wish.fahrenheit
                out += Line(it.degrees("temp", f), strong, 30f, gap = 6f)
                out += Line("${it.words}, ${it.degrees("high", f)} / ${it.degrees("low", f)}", plain, 13f)
                out += Line(wish.city, plain, 11f, gap = 2f)
            }
            "note" -> if (wish.note.isNotBlank()) out += Line(wish.note, plain, 13f, 1.1f, 6f)
        }
        return out
    }

    /** The picture and its words for screen readers, or null when there is nothing to show. Long texts are made smaller, never cut. */
    fun draw(w: Int, h: Int, unit: Float = c.resources.displayMetrics.density): Pair<Bitmap, String>? {
        val lines = lines()
        if (lines.isEmpty() || w <= 0 || h <= 0) return null
        var k = unit * when (wish.size) { 1 -> .85f; 3 -> 1.2f; else -> 1f }
        var set = set(lines, w, k)
        while (height(lines, set, k) > h && k > .2f) { k *= .94f; set = set(lines, w, k) }
        val bmp = Bitmap.createBitmap(w, ceil(height(lines, set, k)).toInt().coerceAtLeast(1), Bitmap.Config.ARGB_8888)
        val canvas = Canvas(bmp)
        lines.forEachIndexed { i, l ->
            if (i > 0) canvas.translate(0f, l.gap * k)
            set[i].draw(canvas)
            canvas.translate(0f, set[i].height.toFloat())
        }
        return bmp to lines.joinToString(". ") { it.text }
    }

    private fun height(l: List<Line>, s: List<StaticLayout>, k: Float) = s.sumOf { it.height } + l.drop(1).sumOf { (it.gap * k).toDouble() }.toFloat()

    private fun set(lines: List<Line>, w: Int, k: Float) = lines.map {
        val p = TextPaint(Paint.ANTI_ALIAS_FLAG or Paint.SUBPIXEL_TEXT_FLAG).apply {
            typeface = font(c, it.font)
            textSize = it.size * k
            color = it.ink
            if (it.quiet) alpha = alpha * 4 / 5
        }
        StaticLayout.Builder.obtain(it.text, 0, it.text.length, p, w)
            .setAlignment(Layout.Alignment.ALIGN_CENTER).setLineSpacing(0f, it.spacing).setIncludePad(true).build()
    }

    companion object {
        const val QURAN = "AmiriQuran-Regular"
        const val ARABIC = "NotoSansArabic-Regular"
        const val BANGLA = "TiroBangla-Regular"
        const val INTER = "Inter-Regular"
        const val GARAMOND = "EBGaramond-Regular"
        const val FIGTREE = "Figtree-Regular"
        const val FIGTREE_STRONG = "Figtree-SemiBold"
        const val PLAYFAIR = "PlayfairDisplay-Regular"
        private val fonts = HashMap<String, Typeface>()
        private fun font(c: Context, n: String) = synchronized(fonts) { fonts.getOrPut(n) { Typeface.createFromAsset(c.assets, "fonts/$n.ttf") } }
    }
}

/** Wakes only when something has to change: after midnight, at a prayer time, when the clock is moved, or once an hour for the weather. */
class Refresh : BroadcastReceiver() {
    override fun onReceive(c: Context, i: Intent) {
        val app = c.applicationContext
        val later = goAsync()
        thread {
            try {
                if (i.action == COUNT) Store(app).countDhikr() else change(app)
                Widget.redraw(app)
                if (i.action != COUNT && Widget.ids(app).isNotEmpty() && Weather.wanted(Store(app).wish)) {
                    Weather.update(app)
                    Widget.redraw(app)
                }
                plan(app)
            } catch (e: Exception) {
                Log.w("Riwaq", "The daily change did not work", e)
            } finally {
                later.finish()
            }
        }
    }

    companion object {
        const val COUNT = "io.github.mirza_n_islam.riwaq.COUNT"
        private const val DUE = "io.github.mirza_n_islam.riwaq.DUE"

        /** Sets the wallpaper whose turn it is, unless it is already there. */
        @Synchronized
        fun change(c: Context) {
            val s = Store(c)
            val id = s.wish.pick(s.wish.now())
            if (id == s.turn) return
            if (id != null) Screen.apply(c, id, s.wish.target, 50)
            s.turn = id
        }

        /** The next moment at which the widget or the wallpaper is out of date, or null when nothing is waiting. */
        fun due(wish: Wish, widgets: Boolean, now: ZonedDateTime): ZonedDateTime? {
            val shown = widgets && wish.on
            if (!shown && !wish.changes) return null
            val minute = now.hour * 60 + now.minute
            val kinds = wish.kinds(now.toLocalDate())
            val prayer = if (shown && "prayer" in kinds) wish.nextPrayer(now)?.second?.takeIf { it > minute } else null
            // the minute after iftar, when the next fast is tomorrow's
            val iftar = if (shown && "fasting" in kinds) wish.fasting(now)?.takeIf { !it.third }?.second?.plus(1)?.takeIf { it < 1440 } else null
            val next = listOfNotNull(prayer, iftar, wish.nextTurn(now), if (shown) wish.nextText(now) else null).minOrNull()
            val day = now.toLocalDate()
            return if (next == null) day.plusDays(1).atStartOfDay(now.zone) else day.atStartOfDay(now.zone).withHour(next / 60).withMinute(next % 60)
        }

        fun plan(c: Context) {
            val a = c.getSystemService(AlarmManager::class.java)
            val p = PendingIntent.getBroadcast(c, 2, Intent(c, Refresh::class.java).setAction(DUE), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
            val s = Store(c)
            val now = s.wish.now()
            val shown = Widget.ids(c).isNotEmpty()
            // when the weather is on the widget, look again when it is an hour old, or soon after a try that failed
            val sky = if (!shown || !Weather.wanted(s.wish)) null else {
                val w = s.weather?.takeIf { it.fresh(s.wish, now.toEpochSecond()) }
                now.plusSeconds(if (w == null) Weather.RETRY else w.at + Weather.EVERY - now.toEpochSecond())
            }
            val at = listOfNotNull(due(s.wish, shown, now), sky).minOrNull()
            // RTC without WAKEUP: a sleeping phone is left asleep and catches up when its screen turns on
            if (at == null) a.cancel(p) else a.set(AlarmManager.RTC, at.toInstant().toEpochMilli() + 500, p)
        }
    }
}
