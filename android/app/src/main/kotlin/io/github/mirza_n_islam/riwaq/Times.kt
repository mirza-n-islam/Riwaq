package io.github.mirza_n_islam.riwaq

import android.icu.util.IslamicCalendar
import android.icu.util.TimeZone
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.YearMonth
import java.time.format.TextStyle
import java.time.temporal.IsoFields
import java.util.Locale
import kotlin.math.abs
import kotlin.math.acos
import kotlin.math.asin
import kotlin.math.atan
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin
import kotlin.math.tan

/** Prayer times from the sun's position: Fajr and Isha at 18 degrees, Asr by the Hanafi rule (Karachi convention). */
object Prayer {
    val NAMES = listOf("Fajr", "Dhuhr", "Asr", "Maghrib", "Isha")

    /** Minutes after local midnight. Null where the sun never reaches the angle. */
    fun times(day: LocalDate, lat: Double, lon: Double, offsetMin: Int): List<Int?> {
        val jd = day.toEpochDay() + 2440587.5
        val phi = Math.toRadians(lat)
        fun noon(t: Double) = 12 + offsetMin / 60.0 - lon / 15 - sun(jd + t - lon / 360).second
        fun at(sign: Int, guess: Double, altitude: (Double) -> Double): Int? {
            var t = guess
            repeat(3) {
                val d = sun(jd + (t - offsetMin / 60.0) / 24).first
                val a = Math.toRadians(altitude(d))
                val c = (sin(a) - sin(phi) * sin(d)) / (cos(phi) * cos(d))
                if (c !in -1.0..1.0) return null
                t = noon(t / 24) + sign * Math.toDegrees(acos(c)) / 15
            }
            return minute(t)
        }
        return listOf(
            at(-1, 5.0) { -18.0 },
            minute(noon(0.5) + 1 / 60.0), // one minute after the sun crosses the meridian
            at(1, 15.0) { d -> Math.toDegrees(atan(1 / (2 + tan(abs(phi - d))))) },
            at(1, 18.0) { -0.833 },
            at(1, 19.0) { -18.0 },
        )
    }

    /** The next prayer after [minute]. After Isha this is tomorrow's Fajr. */
    fun next(day: LocalDate, minute: Int, lat: Double, lon: Double, offsetMin: Int): Pair<String, Int>? {
        times(day, lat, lon, offsetMin).forEachIndexed { i, t -> if (t != null && t > minute) return NAMES[i] to t }
        return times(day.plusDays(1), lat, lon, offsetMin)[0]?.let { NAMES[0] to it }
    }

    /** The care Bangladesh's timetables take at both ends of a fast, in minutes. */
    private const val CARE = 3

    /** The end of sehri and the time of iftar on [day], each moved to the careful side. */
    fun fast(day: LocalDate, lat: Double, lon: Double, offsetMin: Int): Pair<Int, Int>? {
        val t = times(day, lat, lon, offsetMin)
        return ((t[0] ?: return null) - CARE).mod(1440) to ((t[3] ?: return null) + CARE).mod(1440)
    }

    /** The fast that comes next, and whether it is tomorrow's. */
    fun fasting(day: LocalDate, minute: Int, lat: Double, lon: Double, offsetMin: Int): Triple<Int, Int, Boolean>? {
        val (a, b) = fast(day, lat, lon, offsetMin) ?: return null
        if (minute <= b) return Triple(a, b, false)
        return fast(day.plusDays(1), lat, lon, offsetMin)?.let { (c, d) -> Triple(c, d, true) }
    }

    /** When dawn, morning, sunset and night begin: Fajr, sunrise, Maghrib and Isha. A clock time stands in where the sun never gets there. */
    fun moments(day: LocalDate, lat: Double, lon: Double, offsetMin: Int): List<Pair<String, Int>> {
        val t = times(day, lat, lon, offsetMin)
        val sunset = t[3] ?: 1080
        // sunrise is as far before noon as sunset is after it
        val sunrise = if (t[1] != null && t[3] != null) (2 * t[1]!! - 2 - sunset).mod(1440) else 360
        val night = t[4]?.takeIf { it > sunset } ?: minOf(sunset + 80, 1439)
        return listOf("fajr" to (t[0]?.takeIf { it < sunrise } ?: maxOf(sunrise - 80, 0)), "morning" to sunrise, "maghrib" to sunset, "night" to night)
    }

    private fun minute(h: Double) = (h * 60).roundToInt().mod(1440)

    /** Declination in radians and the equation of time in hours. */
    private fun sun(jd: Double): Pair<Double, Double> {
        val d = jd - 2451545.0
        val g = Math.toRadians(357.529 + 0.98560028 * d)
        val q = 280.459 + 0.98564736 * d
        val l = Math.toRadians(q + 1.915 * sin(g) + 0.020 * sin(2 * g))
        val e = Math.toRadians(23.439 - 0.00000036 * d)
        val eq = q / 15 - Math.toDegrees(atan2(cos(e) * sin(l), cos(l))) / 15
        return asin(sin(e) * sin(l)) to eq - 24 * Math.round(eq / 24)
    }
}

/** Dates in the Umm al-Qura calendar, moved by [adjust] days for local moon sighting. */
class Hijri(val day: Int, val month: Int, val year: Int) {
    val name get() = MONTHS[month]
    val label get() = "$day $name $year"

    companion object {
        val MONTHS = listOf(
            "Muharram", "Safar", "Rabi al-Awwal", "Rabi al-Thani", "Jumada al-Ula", "Jumada al-Akhirah",
            "Rajab", "Sha’ban", "Ramadan", "Shawwal", "Dhu al-Qa’dah", "Dhu al-Hijjah",
        )

        fun of(day: LocalDate, adjust: Int): Hijri {
            val c = IslamicCalendar(TimeZone.GMT_ZONE)
            c.calculationType = IslamicCalendar.CalculationType.ISLAMIC_UMALQURA
            c.timeInMillis = (day.toEpochDay() + adjust) * 86_400_000
            return Hijri(c[IslamicCalendar.DAY_OF_MONTH], c[IslamicCalendar.MONTH], c[IslamicCalendar.YEAR])
        }

        /** The day's place in the Islamic calendar, if it has one: a name, and how many days (or Fridays) into it we are. */
        fun occasion(day: LocalDate, adjust: Int): Pair<String, Int>? {
            val h = of(day, adjust)
            val d = h.day
            return when {
                h.month == 8 && d <= 20 -> "ramadan" to d - 1
                h.month == 8 -> "lastten" to d - 21
                h.month == 9 && d <= 3 -> "eidfitr" to d - 1
                h.month == 11 && d <= 8 -> "dhulhijja" to d - 1
                h.month == 11 && d == 9 -> "arafah" to 0
                h.month == 11 && d in 10..13 -> "eidadha" to d - 10
                h.month == 0 && d in 9..10 -> "ashura" to d - 9
                day.dayOfWeek == DayOfWeek.FRIDAY -> "jumuah" to day.get(IsoFields.WEEK_OF_WEEK_BASED_YEAR)
                d in 13..15 -> "white" to d - 13
                else -> null
            }
        }

        /** Days until 1 Ramadan and its year. Zero while it is Ramadan. */
        fun toRamadan(day: LocalDate, adjust: Int): Pair<Int, Int> {
            for (n in 0..400) of(day.plusDays(n.toLong()), adjust).let { if (it.month == 8) return n to it.year }
            error("a year without Ramadan")
        }
    }
}

/** 15:06 or, with twelve hours, 3:06 PM. */
fun clock(minute: Int, hour12: Boolean) =
    if (hour12) "%d:%02d %s".format(Locale.ROOT, (minute / 60 + 11) % 12 + 1, minute % 60, if (minute < 720) "AM" else "PM") else hhmm(minute)

fun hhmm(minute: Int) = "%02d:%02d".format(Locale.ROOT, minute / 60, minute % 60)

fun longDate(d: LocalDate) =
    "${d.dayOfWeek.getDisplayName(TextStyle.FULL, Locale.ENGLISH)}, ${d.dayOfMonth} ${YearMonth.from(d).month.getDisplayName(TextStyle.FULL, Locale.ENGLISH)}"
