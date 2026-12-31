package io.github.mirza_n_islam.riwaq

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.time.LocalDate
import java.time.ZoneId
import java.time.ZonedDateTime

/** Everything Riwaq remembers: the interface's own settings, what the widget shows, and the pictures the person added. */
class Store(private val context: Context) {
    private val prefs = context.getSharedPreferences("riwaq", Context.MODE_PRIVATE)
    val ownDir = File(context.filesDir, "own").apply { mkdirs() }

    var ui: String?
        get() = prefs.getString("ui", null)
        set(v) = prefs.edit().putString("ui", v).apply()

    var wish: Wish
        get() = Wish.parse(prefs.getString("wish", null))
        set(v) = prefs.edit().putString("wish", v.json.toString()).apply()

    /** The wallpaper Riwaq last set by itself, so it is not set again before its turn is over. */
    var turn: String?
        get() = prefs.getString("turn", null)
        set(v) = prefs.edit().putString("turn", v).apply()

    /** The last weather, only there when the weather has been on the widget. */
    var weather: Weather?
        get() = prefs.getString("weather", null)?.let { Weather(JSONObject(it)) }
        set(v) = prefs.edit().putString("weather", v?.json?.toString()).apply()

    var own: JSONArray
        get() = JSONArray(prefs.getString("own", "[]"))
        private set(v) = prefs.edit().putString("own", v.toString()).apply()

    fun addOwn(o: JSONObject) {
        own = JSONArray(listOf(o) + own.items())
    }

    fun removeOwn(id: String) {
        if (!OWN.matches(id)) return
        own = JSONArray(own.items().filter { it.getString("id") != id })
        for (s in listOf("-p.jpg", "-t.jpg")) File(ownDir, id + s).delete()
    }

    /** Counts one dhikr. The interface's own copy is kept in step, since both show it. */
    fun countDhikr() {
        val w = wish.json
        val (d, n) = Dhikr.next(wish.dhikrWord, wish.dhikr, wish.dhikrTurns)
        wish = Wish(w.put("dhikr", n).put("dhikrWord", d.name))
        ui?.let { ui = JSONObject(it).put("dk", n).put("dn", d.name).toString() }
    }

    /** The picture for a wallpaper id, or null if there is none. */
    fun open(id: String, kind: String = "p") = when {
        !ID.matches(id) -> null
        OWN.matches(id) -> File(ownDir, "$id-$kind.jpg").takeIf { it.exists() }?.inputStream()
        else -> runCatching { context.assets.open("wallpapers/$id-$kind.jpg") }.getOrNull()
    }

    companion object {
        private val ID = Regex("[a-z0-9_]+")
        val OWN = Regex("own[0-9]+")
    }
}

fun JSONArray.items(): List<JSONObject> = List(length()) { getJSONObject(it) }
private fun JSONArray?.names(): List<String> = this?.let { a -> List(a.length()) { a.getString(it) } } ?: emptyList()

/** What the interface asked the phone to show. */
class Wish(val json: JSONObject) {
    val on get() = json.optBoolean("on")
    val kinds get() = json.optJSONArray("kinds").names()
    /** The chosen time zone, or the phone's own. */
    val zone: ZoneId get() = json.optString("zone").takeIf { it.isNotEmpty() }?.let { runCatching { ZoneId.of(it) }.getOrNull() } ?: ZoneId.systemDefault()
    fun now(): ZonedDateTime = ZonedDateTime.now(zone)
    private val ramadanMode get() = json.optBoolean("ramadanMode")
    /** The widgets for a day. Ramadan mode adds the days left before the month, and sehri and iftar in it. */
    fun kinds(day: LocalDate): List<String> {
        if (!on) return emptyList()
        if (!ramadanMode) return kinds
        val left = Hijri.toRamadan(day, adjust).first
        val guest = if (left == 0) "fasting" else if (left <= 30) "ramadan" else return kinds
        if (guest in kinds) return kinds
        return (kinds + guest).sortedBy { ORDER.indexOf(it) }
    }
    val allPrayers get() = json.optBoolean("allPrayers")
    val arabicFont get() = json.optString("arabicFont")
    val banglaFont get() = json.optString("banglaFont")
    val font get() = json.optString("font")
    /** How clear the words of one widget are, from 1 down to 0.2. */
    fun clear(kind: String) = 1f - (json.optJSONObject("fades")?.optInt(kind) ?: 0).coerceIn(0, 80) / 100f
    fun ink(kind: String) = ((255 * clear(kind)).toInt() shl 24) or 0xF8F3E9
    val size get() = json.optInt("size", 2)
    val verse: JSONObject? get() = json.optJSONObject("verse")
    val translation get() = json.optBoolean("translation", true)
    val note get() = json.optString("note")
    val dhikr get() = json.optInt("dhikr")
    val dhikrWord get() = Dhikr.of(json.optString("dhikrWord"))
    val dhikrTurns get() = json.optJSONArray("dhikrTurns").names().map { Dhikr.of(it) }.ifEmpty { Dhikr.first }
    /** The words beside the dhikr counter: ar, en and bn. */
    val dhikrWords get() = json.optJSONArray("dhikrWords").names().ifEmpty { listOf("ar") }
    val adjust get() = json.optInt("adjust")
    val city get() = json.optString("city", "Dhaka")
    val fahrenheit get() = json.optBoolean("fahrenheit")
    /** Null until it is chosen in Riwaq: then the clock follows the phone. */
    val hour12: Boolean? get() = if (json.has("hour12")) json.optBoolean("hour12") else null
    val lat get() = json.optDouble("lat", 23.81)
    val lon get() = json.optDouble("lon", 90.41)
    /** How solid the widget's background is, 0 to 100. */
    val back get() = json.optInt("back", 55)
    /** home, lock or both. */
    val target get() = json.optString("target", "both")
    /** Wallpapers that take turns, a new one every so many minutes. Version 1.0 called a daily list `daily`. */
    val turns get() = (json.optJSONArray("turns") ?: json.optJSONArray("daily")).names()
    val every get() = json.optInt("every", if (turns.isEmpty()) 0 else DAY).coerceIn(0, DAY)
    private fun group(kind: String, key: String) = json.optJSONObject(kind)?.optJSONArray(key).names()
    private fun has(kind: String) = (json.optJSONObject(kind)?.length() ?: 0) > 0

    /** Whether Riwaq changes the wallpaper by itself. */
    val changes get() = has("seasons") || every > 0 && turns.isNotEmpty() || has("moments")

    /** The wallpaper for this moment, or null when it stays as it is. The calendar comes first, then turns, then the parts of the day. The desktop app follows the same rules. */
    fun pick(now: ZonedDateTime): String? {
        val day = now.toLocalDate()
        val minute = now.hour * 60 + now.minute
        fun turn(l: List<String>, n: Long) = l.takeIf { it.isNotEmpty() }?.let { it[Math.floorMod(n, it.size)] }
        Hijri.occasion(day, adjust)?.let { (k, n) -> turn(group("seasons", k), n.toLong()) }?.let { return it }
        if (every > 0) turn(turns, (day.toEpochDay() * DAY + minute) / every)?.let { return it }
        if (!has("moments")) return null
        return turn(group("moments", part(now).first), day.toEpochDay() + 719_163)
    }

    private fun parts(now: ZonedDateTime) = Prayer.moments(now.toLocalDate(), lat, lon, now.offset.totalSeconds / 60)
    private fun part(now: ZonedDateTime) = parts(now).let { l -> l.lastOrNull { it.second <= now.hour * 60 + now.minute } ?: l.last() }

    /** The next minute of today at which [pick] may answer differently, or null when that is not before midnight. */
    fun nextTurn(now: ZonedDateTime): Int? {
        val minute = now.hour * 60 + now.minute
        val turn = if (every > 0 && turns.isNotEmpty()) (minute / every + 1) * every else null
        val part = if (has("moments")) parts(now).firstOrNull { it.second > minute }?.second else null
        return listOfNotNull(turn, part).minOrNull()?.takeIf { it < DAY }
    }

    /** The text for the widget. On a day of the Islamic calendar it is one that names the day. */
    fun text(now: ZonedDateTime): JSONObject? {
        val day = now.toLocalDate()
        val named = Hijri.occasion(day, adjust)?.let { (k, n) -> json.optJSONObject("dayTexts")?.optJSONArray(k)?.items()?.takeIf { it.isNotEmpty() && has("seasons") && group("seasons", k).isNotEmpty() }?.let { it[n % it.size] } }
        return named ?: texts.takeIf { textEvery > 0 && it.isNotEmpty() }?.let { it[Math.floorMod((day.toEpochDay() * DAY + now.hour * 60 + now.minute) / textEvery, it.size)] } ?: verse
    }

    /** The texts of a mood when they take turns, a new one every so many minutes. Empty when one text stays. */
    private val texts get() = json.optJSONArray("texts")?.items() ?: emptyList()
    private val textEvery get() = json.optInt("textEvery").coerceIn(0, DAY)

    /** The next minute of today at which [text] answers differently, or null when that is not before midnight. */
    fun nextText(now: ZonedDateTime): Int? =
        if (textEvery == 0 || texts.size < 2 || "verse" !in kinds) null else (((now.hour * 60 + now.minute) / textEvery + 1) * textEvery).takeIf { it < DAY }

    fun prayers(now: ZonedDateTime) = Prayer.times(now.toLocalDate(), lat, lon, now.offset.totalSeconds / 60)
    fun fasting(now: ZonedDateTime) = Prayer.fasting(now.toLocalDate(), now.hour * 60 + now.minute, lat, lon, now.offset.totalSeconds / 60)

    fun nextPrayer(now: ZonedDateTime) =
        Prayer.next(now.toLocalDate(), now.hour * 60 + now.minute, lat, lon, now.offset.totalSeconds / 60)

    companion object {
        private const val DAY = 1440
        private val ORDER = listOf("clock", "hijri", "verse", "prayer", "fasting", "ramadan", "dhikr", "weather", "note")
        fun parse(s: String?) = Wish(if (s == null) JSONObject() else JSONObject(s))
    }
}
