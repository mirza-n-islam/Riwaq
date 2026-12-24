package io.github.mirza_n_islam.riwaq

import android.content.Context
import org.json.JSONObject
import java.net.URL
import java.util.Locale
import javax.net.ssl.HttpsURLConnection
import kotlin.math.abs
import kotlin.math.roundToInt

/**
 * The weather in the chosen city, from Open-Meteo.com. This is the only thing Riwaq asks the internet for, and only
 * while the weather is on the widget. The desktop app follows the same rules, see weather.rs.
 */
class Weather(val json: JSONObject) {
    val at get() = json.getLong("at")
    val words get() = words(json.getInt("code"))

    private fun isFor(w: Wish) = json.optDouble("lat") == near(w.lat) && json.optDouble("lon") == near(w.lon)

    /** Whether it can be shown for this city now. A clock that was set back counts as too old. */
    fun shows(w: Wish, now: Long) = isFor(w) && now - at in 0 until OLD
    fun fresh(w: Wish, now: Long) = isFor(w) && now - at in 0 until EVERY

    fun degrees(key: String, fahrenheit: Boolean): String {
        val v = json.getDouble(key).let { if (fahrenheit) it * 1.8 + 32 else it }.roundToInt()
        return (if (v < 0) "−" else "") + abs(v) + "°"
    }

    companion object {
        /** Seconds until it is asked for again, and after which it is too old to show. */
        const val EVERY = 3600L
        private const val OLD = 3 * 3600L
        const val RETRY = 900L

        fun wanted(w: Wish) = w.on && "weather" in w.kinds

        /** About ten kilometres, close enough for the weather and no more exact than it has to be. */
        private fun near(v: Double) = (v * 10).roundToInt() / 10.0

        fun url(w: Wish) = String.format(
            Locale.ROOT,
            "https://api.open-meteo.com/v1/forecast?latitude=%.1f&longitude=%.1f&current=temperature_2m,weather_code&daily=temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=1",
            near(w.lat), near(w.lon),
        )

        fun read(answer: String, w: Wish, now: Long): Weather {
            val a = JSONObject(answer)
            val c = a.getJSONObject("current")
            val d = a.getJSONObject("daily")
            return Weather(
                JSONObject().put("at", now).put("lat", near(w.lat)).put("lon", near(w.lon)).put("code", c.getInt("weather_code")).put("temp", c.getDouble("temperature_2m"))
                    .put("high", d.getJSONArray("temperature_2m_max").getDouble(0)).put("low", d.getJSONArray("temperature_2m_min").getDouble(0)),
            )
        }

        /** Asks when it is wanted and the last answer is an hour old. Returns false only when there was no answer. */
        @Synchronized
        fun update(c: Context): Boolean {
            val s = Store(c)
            val w = s.wish
            val now = System.currentTimeMillis() / 1000
            if (!wanted(w) || s.weather?.fresh(w, now) == true) return true
            return runCatching {
                val u = URL(url(w)).openConnection() as HttpsURLConnection
                try {
                    // Android gives a widget about ten seconds in all
                    u.connectTimeout = 4000
                    u.readTimeout = 4000
                    u.setRequestProperty("User-Agent", "Riwaq")
                    check(u.responseCode == 200)
                    val body = u.inputStream.use { it.text(100_000) }
                    s.weather = read(body, w, now)
                } finally {
                    u.disconnect()
                }
            }.isSuccess
        }

        private fun java.io.InputStream.text(max: Int): String {
            val out = java.io.ByteArrayOutputStream()
            val b = ByteArray(4096)
            while (true) {
                val n = read(b)
                if (n < 0) return out.toString("UTF-8")
                out.write(b, 0, n)
                check(out.size() <= max)
            }
        }

        /** The weather codes of the World Meteorological Organization that Open-Meteo uses. */
        fun words(code: Int) = when (code) {
            0 -> "Clear sky"
            1 -> "Mostly clear"
            2 -> "Partly cloudy"
            3 -> "Cloudy"
            45, 48 -> "Fog"
            51, 53, 55 -> "Drizzle"
            56, 57, 66, 67 -> "Freezing rain"
            61 -> "Light rain"
            63 -> "Rain"
            65 -> "Heavy rain"
            71 -> "Light snow"
            73, 77 -> "Snow"
            75 -> "Heavy snow"
            80, 81 -> "Rain showers"
            82 -> "Heavy showers"
            85, 86 -> "Snow showers"
            95, 96, 99 -> "Thunderstorm"
            else -> "Weather"
        }
    }
}
