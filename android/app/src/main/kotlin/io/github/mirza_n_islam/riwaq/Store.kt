package io.github.mirza_n_islam.riwaq

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.time.LocalDate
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

    /** The day the daily wallpaper last changed, so a restart does not change it again. */
    var changedOn: Long
        get() = prefs.getLong("changedOn", 0)
        set(v) = prefs.edit().putLong("changedOn", v).apply()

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
        val n = w.optInt("dhikr") % 33 + 1
        wish = Wish(w.put("dhikr", n))
        ui?.let { ui = JSONObject(it).put("dk", n).toString() }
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

/** What the interface asked the phone to show. */
class Wish(val json: JSONObject) {
    val on get() = json.optBoolean("on")
    val kinds get() = json.optJSONArray("kinds")?.let { a -> List(a.length()) { a.getString(it) } } ?: emptyList()
    val size get() = json.optInt("size", 2)
    val verse: JSONObject? get() = json.optJSONObject("verse")
    val translation get() = json.optBoolean("translation", true)
    val note get() = json.optString("note")
    val dhikr get() = json.optInt("dhikr")
    val adjust get() = json.optInt("adjust")
    val city get() = json.optString("city", "Dhaka")
    val lat get() = json.optDouble("lat", 23.81)
    val lon get() = json.optDouble("lon", 90.41)
    /** Wallpapers to take turns, one a day. Empty when the daily change is off. */
    val daily get() = json.optJSONArray("daily")?.let { a -> List(a.length()) { a.getString(it) } } ?: emptyList()

    fun nextPrayer(now: ZonedDateTime) =
        Prayer.next(now.toLocalDate(), now.hour * 60 + now.minute, lat, lon, now.offset.totalSeconds / 60)

    fun dailyFor(day: LocalDate) = daily.takeIf { it.isNotEmpty() }?.let { it[Math.floorMod(day.toEpochDay(), it.size)] }

    companion object {
        fun parse(s: String?) = Wish(if (s == null) JSONObject() else JSONObject(s))
    }
}
