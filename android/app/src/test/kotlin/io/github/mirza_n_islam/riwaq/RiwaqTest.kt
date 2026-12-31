package io.github.mirza_n_islam.riwaq

import android.app.Application
import android.graphics.Bitmap
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.io.File
import java.time.LocalDate
import java.time.ZonedDateTime

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w411dp-h891dp-xxhdpi")
class RiwaqTest {
    private val app: Application get() = RuntimeEnvironment.getApplication()
    private val day = LocalDate.of(2026, 12, 23)
    private val noon = ZonedDateTime.parse("2026-12-23T12:30:00+06:00[Asia/Dhaka]")

    /** The same dates and times as the desktop app and the design. */
    @Test
    fun datesMatchTheDesktopApp() {
        assertEquals("14 Rajab 1448", Hijri.of(day, 0).label)
        assertEquals("13 Rajab 1448", Hijri.of(day, -1).label)
        assertEquals("1 Ramadan 1446", Hijri.of(LocalDate.of(2025, 3, 1), 0).label)
        assertEquals("1 Shawwal 1445", Hijri.of(LocalDate.of(2024, 4, 10), 0).label)
        assertEquals(47 to 1448, Hijri.toRamadan(day, 0))
        assertEquals(0, Hijri.toRamadan(LocalDate.of(2025, 3, 5), 0).first)
        assertEquals("Wednesday, 23 December", longDate(day))
    }

    @Test
    fun prayerTimesMatchTheDesktopApp() {
        assertEquals(listOf("05:16", "11:58", "15:41", "17:17", "18:38"), Prayer.times(day, 23.81, 90.41, 360).map { hhmm(it!!) })
        assertEquals("Asr", Prayer.next(day, 750, 23.81, 90.41, 360)!!.first)
        assertEquals("Fajr", Prayer.next(day, 1430, 23.81, 90.41, 360)!!.first)
        assertNull("no true night in London at midsummer", Prayer.times(LocalDate.of(2026, 6, 21), 51.51, -0.13, 60)[4])
    }

    /** The words themselves always come from the shared, sourced list. */
    private val verse by lazy {
        val all = JSONObject(File("../../content/texts.json").readText())
        all.keys().asSequence().flatMap { all.getJSONArray(it).items() }.first { it.getString("ref") == "Yusuf 12:86" }
    }

    private fun wish(vararg kinds: String, daily: List<String> = emptyList()) = Wish(
        JSONObject().put("on", true).put("kinds", JSONArray(kinds.toList())).put("size", 2).put("note", "Begin with the intention").put("dhikr", 32).put("city", "Dhaka").put("lat", 23.81).put("lon", 90.41)
            .put("daily", JSONArray(daily))
            .put("verse", verse),
    )

    @Test
    fun wakesOnlyWhenSomethingChanges() {
        val midnight = "2026-12-24T00:00+06:00[Asia/Dhaka]"
        assertNull(Refresh.due(wish("verse"), widgets = false, noon))
        assertEquals(midnight, Refresh.due(wish("verse", "clock"), widgets = true, noon).toString())
        assertEquals("2026-12-23T15:41+06:00[Asia/Dhaka]", Refresh.due(wish("prayer"), widgets = true, noon).toString())
        assertEquals(midnight, Refresh.due(wish("prayer"), widgets = true, noon.withHour(23)).toString())
        assertEquals(midnight, Refresh.due(wish(daily = listOf("putra")), widgets = false, noon).toString())
    }

    private fun list(vararg ids: String) = JSONArray(ids.toList())

    /** Version 1.0 saved its daily list under another name. It keeps working before the app is opened again. */
    @Test
    fun dailyWallpaperTakesTurns() {
        val w = wish(daily = listOf("a", "b", "c"))
        assertEquals(setOf("a", "b", "c"), (0L..2L).map { w.pick(noon.plusDays(it)) }.toSet())
        assertEquals(w.pick(noon), w.pick(noon.plusHours(10)))
        assertNull(wish().pick(noon))
    }

    /** The same order as State::picture on the desktop: the calendar, then turns, then the parts of the day. */
    @Test
    fun theCalendarBeatsTurnsAndTurnsBeatTheDay() {
        val w = wish()
        w.json.put("moments", JSONObject().put("morning", list("sun")).put("night", list("stars")))
        assertEquals("sun", w.pick(noon))
        assertEquals("stars", w.pick(noon.withHour(23)))
        assertEquals("stars", w.pick(noon.withHour(1)))
        assertEquals("2026-12-23T17:17+06:00[Asia/Dhaka]", Refresh.due(w, widgets = false, noon).toString())
        w.json.put("every", 60).put("turns", list("a", "b"))
        assertEquals(setOf("a", "b"), setOf(w.pick(noon), w.pick(noon.plusHours(1))))
        assertEquals("2026-12-23T13:00+06:00[Asia/Dhaka]", Refresh.due(w, widgets = false, noon).toString())
        w.json.put("seasons", JSONObject().put("white", list("moon")))
        assertEquals("the 14th of Rajab is one of the white days", "moon", w.pick(noon))
    }

    @Test
    fun daysOfTheIslamicCalendarMatchTheDesktopApp() {
        fun on(y: Int, m: Int, d: Int) = Hijri.occasion(LocalDate.of(y, m, d), 0)
        assertEquals("ramadan" to 6, on(2025, 3, 7))
        assertEquals("lastten", on(2025, 3, 21)!!.first)
        assertEquals("eidfitr", on(2024, 4, 10)!!.first)
        assertEquals("arafah", on(2025, 6, 5)!!.first)
        assertEquals("white" to 1, Hijri.occasion(day, 0))
        assertEquals(listOf("fajr", "morning", "maghrib", "night"), Prayer.moments(day, 23.81, 90.41, 360).map { it.first })
        assertEquals(listOf("12:05 AM", "12:00 PM", "3:06 PM", "15:06"), listOf(clock(5, true), clock(720, true), clock(906, true), clock(906, false)))
        assertEquals("06:37", hhmm(Prayer.moments(day, 23.81, 90.41, 360)[1].second))
    }

    @Test
    fun wordsOnAPictureAreWhole() {
        val b = Screen.withWords(app, Store(app).open("putra")!!.use(android.graphics.BitmapFactory::decodeStream), verse)
        assertEquals(1440 to 2560, b.width to b.height)
        File("build/words.jpg").outputStream().use { b.compress(Bitmap.CompressFormat.JPEG, 85, it) }
    }

    /** The launcher shows one icon, and it is the one 1.0 had until another is chosen. */
    @Test
    fun theLauncherShowsOneIcon() {
        val i = android.content.Intent(android.content.Intent.ACTION_MAIN).addCategory(android.content.Intent.CATEGORY_LAUNCHER).setPackage(app.packageName)
        assertEquals(listOf("${app.packageName}.MainActivity"), app.packageManager.queryIntentActivities(i, 0).map { it.activityInfo.name })
    }

    @Test
    fun setsAWallpaperOnlyWhenItsTurnComes() {
        val s = Store(app)
        s.wish = wish(daily = listOf("putra"))
        Refresh.change(app)
        assertEquals("putra", s.turn)
        s.wish = wish()
        Refresh.change(app)
        assertNull(s.turn)
    }

    @Test
    fun widgetTextFitsAndIsNeverCut() {
        for ((w, h) in listOf(900 to 700, 900 to 260, 420 to 420)) {
            val all = wish("clock", "hijri", "verse", "prayer", "ramadan", "note").apply { json.put("hour12", false) }
            val (b, words) = Words(app, all, noon).draw(w, h)!!
            assertTrue("$w x $h gave ${b.height}", b.width == w && b.height <= h)
            assertTrue("Yusuf 12:86" in words && "Asr 15:41" in words && "calculated" !in words && "47 days to Ramadan 1448" in words)
            File("build/widget-$w-$h.png").outputStream().use { b.compress(Bitmap.CompressFormat.PNG, 100, it) }
        }
        assertNull(Words(app, Wish(JSONObject()), noon).draw(900, 700))
        fun face(set: JSONObject.() -> Unit) = Widget.views(app, wish("clock").apply { json.set() }, 900, 400, noon)
            .apply(app, null).findViewById<android.widget.TextClock>(R.id.clock).let { "${it.format12Hour} ${it.format24Hour}" }
        assertEquals("h:mm a h:mm a", face { put("hour12", true) })
        assertEquals("HH:mm HH:mm", face { put("hour12", false) })
        assertEquals("h:mm HH:mm", face { })
        fun counter(vararg words: String) = Widget.views(app, Wish(JSONObject().put("on", true).put("dhikr", 5).put("kinds", JSONArray(listOf("dhikr"))).put("dhikrWords", JSONArray(words.toList()))), 900, 400, noon)
            .apply(app, null).findViewById<android.widget.TextView>(R.id.dhikr).text.toString()
        assertEquals("${Dhikr.entries[0].ar}   5 of 33", counter())
        assertEquals("${Dhikr.entries[0].ar}   5 of 33\nSubhanAllah  ·  Glory be to Allah\nসুবহানাল্লাহ", counter("ar", "en", "me", "bn"))
        assertEquals("5 of 33\nসুবহানাল্লাহ", counter("bn"))
    }

    @Test
    fun aMoodBringsANewTextByItself() {
        val texts = """[{"ar":"a","en":"x","ref":"1"},{"ar":"b","en":"y","ref":"2"},{"ar":"c","en":"z","ref":"3"}]"""
        fun w(every: Int) = Wish(JSONObject("""{"on":true,"kinds":["verse"],"textEvery":$every,"texts":$texts,"verse":{"ar":"d","en":"w","ref":"4"}}"""))
        val days = (0L..3L).map { w(1440).text(noon.plusDays(it))!!.getString("ref") }
        assertEquals(3, days.toSet().size)
        assertEquals(days[0], days[3])
        assertEquals("4", w(0).text(noon)!!.getString("ref"))
        assertEquals("the same count as the desktop", listOf("1", "2", "3")[Math.floorMod(noon.toLocalDate().toEpochDay(), 3)], days[0])
        assertEquals(13, Refresh.due(w(60), widgets = true, noon)!!.hour)
        assertEquals(0, Refresh.due(w(1440), widgets = true, noon)!!.hour)
    }

    @Test
    fun weatherIsReadShownAndGrowsOld() {
        val w = wish("weather", "verse")
        val now = noon.toEpochSecond()
        val answer = """{"current":{"temperature_2m":14.6,"weather_code":45},"daily":{"temperature_2m_max":[25.4],"temperature_2m_min":[13.5]}}"""
        val sky = Weather.read(answer, w, now)
        assertEquals("15° Fog 78°", "${sky.degrees("temp", false)} ${sky.words} ${sky.degrees("high", true)}")
        assertTrue("latitude=23.8&longitude=90.4&" in Weather.url(w))
        assertTrue(sky.fresh(w, now + 3599) && !sky.fresh(w, now + 3600) && sky.shows(w, now + 3600) && !sky.shows(w, now + 10800) && !sky.shows(w, now - 1))
        assertTrue(runCatching { Weather.read("""{"error":true}""", w, now) }.isFailure)
        assertTrue(!Weather.wanted(wish("verse")) && Weather.wanted(w))
        Store(app).weather = sky
        val (b, words) = Words(app, w, noon).draw(900, 500)!!
        assertTrue("15°. Fog, 25° / 14°. Dhaka" in words && b.height <= 500)
        File("build/widget-weather.png").outputStream().use { b.compress(Bitmap.CompressFormat.PNG, 100, it) }
        assertTrue("an old one is hidden", "Fog" !in Words(app, w, noon.plusHours(4)).draw(900, 500)!!.second)
    }

    @Test
    fun cropFillsTheScreenWithoutStretching() {
        val a = Screen.crop(1080, 1920, 1080, 2400, 50)
        assertEquals(864, a.width())
        assertEquals(1920, a.height())
        assertEquals(0, Screen.crop(4000, 2000, 1080, 2400, 0).left)
        assertEquals(4000, Screen.crop(4000, 2000, 1080, 2400, 100).right)
    }

    @Test
    fun picturesAreFoundAndOddNamesRefused() {
        val s = Store(app)
        assertNotNull(s.open("putra"))
        assertNull(s.open("../putra"))
        assertNull(s.open("own123"))
        assertNull(s.open("missing"))
        assertEquals("My mosque 1", Screen.title("My_mosque-1.jpg"))
        assertEquals("My wallpaper", Screen.title(""))
    }

    @Test
    fun after33TheNextDhikrComes() {
        val s = Store(app)
        s.ui = """{"dk":32}"""
        s.wish = wish("dhikr")
        s.countDhikr()
        assertEquals("hamd 0", "${s.wish.dhikrWord} ${s.wish.dhikr}")
        s.countDhikr()
        val ui = JSONObject(s.ui!!)
        assertEquals("hamd 1", "${ui.getString("dn")} ${ui.getInt("dk")}")
        repeat(33 * 3 + 1) { s.countDhikr() }
        assertEquals("subhan 1", "${s.wish.dhikrWord} ${s.wish.dhikr}")
    }

    @Test
    fun everyDhikrIsCountedAsOftenAsItsHadithSays() {
        assertEquals("33 33 34 33", Dhikr.first.joinToString(" ") { "${it.times}" })
        val s = Store(app)
        s.ui = "{}"
        s.wish = wish("dhikr").apply { json.put("dhikr", 99).put("dhikrWord", "bihamdih").put("dhikrTurns", list("bihamdih", "khalqih")) }
        s.countDhikr()
        assertEquals("khalqih 0", "${s.wish.dhikrWord} ${s.wish.dhikr}")
        fun counter(h: Int) = Widget.views(app, wish("dhikr").apply { json.put("dhikr", 5).put("dhikrWord", "durood") }, 900, h, noon)
            .apply(app, null).findViewById<android.widget.TextView>(R.id.dhikr).text.toString()
        assertEquals("5 of 33\n${Dhikr.of("durood").ar}", counter(900))
        assertEquals("a widget too small for all of it shows its name", "5 of 33\nDurood Ibrahim", counter(70))
    }

    @Test
    fun sehriAndIftarAreOnTheCarefulSide() {
        assertEquals(listOf("05:13", "17:20"), Prayer.fast(day, 23.81, 90.41, 360)!!.toList().map { hhmm(it) })
        assertEquals(false, Prayer.fasting(day, 1040, 23.81, 90.41, 360)!!.third)
        assertEquals(true, Prayer.fasting(day, 1041, 23.81, 90.41, 360)!!.third)
        val w = wish("fasting")
        assertEquals("2026-12-23T17:21+06:00[Asia/Dhaka]", Refresh.due(w, widgets = true, noon).toString())
        assertTrue("Sehri ends 05:13. Iftar 17:20. Today" in Words(app, w.apply { json.put("hour12", false) }, noon).draw(900, 500)!!.second)
        assertTrue("Tomorrow" in Words(app, w, noon.withHour(20)).draw(900, 500)!!.second)
    }

    @Test
    fun allFivePrayersInTheChosenTimeZone() {
        val w = wish("prayer").apply { json.put("allPrayers", true).put("hour12", false).put("zone", "Asia/Dhaka").put("fades", JSONObject().put("prayer", 50)) }
        val (b, words) = Words(app, w, noon).draw(900, 500)!!
        assertEquals("Fajr  05:16. Dhuhr  11:58. Asr  15:41. Maghrib  17:17. Isha  18:38", words)
        File("build/widget-prayers.png").outputStream().use { b.compress(Bitmap.CompressFormat.PNG, 100, it) }
        assertEquals("Asia/Dhaka", w.now().zone.id)
        assertEquals(java.time.ZoneId.systemDefault(), Wish(JSONObject().put("zone", "Not/AZone")).zone)
        assertEquals(0x7FF8F3E9, w.ink("prayer"))
        assertEquals(1f, w.clear("clock"))
    }

    @Test
    fun ramadanModeBringsItsWidgetsByItself() {
        val w = wish("clock", "note").apply { json.put("ramadanMode", true) }
        val start = (0L..400L).map { day.plusDays(it) }.first { Hijri.toRamadan(it, 0).first == 0 }
        assertEquals(listOf("clock", "note"), w.kinds(start.minusDays(31)))
        assertEquals(listOf("clock", "ramadan", "note"), w.kinds(start.minusDays(30)))
        assertEquals(listOf("clock", "fasting", "note"), w.kinds(start))
        assertEquals(listOf("clock", "note"), wish("clock", "note").kinds(start))
    }

    @Test
    fun appliesAWallpaper() {
        Screen.apply(app, "putra", "both", 50)
        assertTrue(runCatching { Screen.apply(app, "missing", "both", 50) }.isFailure)
    }
}
