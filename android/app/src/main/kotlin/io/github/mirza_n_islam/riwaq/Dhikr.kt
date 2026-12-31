package io.github.mirza_n_islam.riwaq

import org.json.JSONArray
import org.json.JSONObject

/** One dhikr of content/dhikr.json, which the desktop app reads too. [times] is how often it is said, 33 where its source gives no number. */
class Dhikr private constructor(o: JSONObject) {
    val name: String = o.getString("key")
    val short: String = o.getString("nm")
    val ar: String = o.getString("ar")
    val en: String = o.getString("en")
    val meaning: String = o.getString("me")
    val bn: String = o.getString("bn")
    val meaningBn: String = o.getString("mb")
    val times = o.getInt("of")
    override fun toString() = name

    companion object {
        val entries by lazy {
            val all = JSONArray(Dhikr::class.java.getResourceAsStream("/dhikr.json")!!.reader().readText())
            (0 until all.length()).map { Dhikr(all.getJSONObject(it)) }
        }
        /** The four that take turns until the person chooses others. */
        val first get() = entries.take(4)
        fun of(key: String) = entries.find { it.name == key } ?: entries[0]

        /** One more. The last one brings the next of [turns], so the words to say now are always the ones on the widget. */
        fun next(at: Dhikr, n: Int, turns: List<Dhikr>): Pair<Dhikr, Int> = when (val i = turns.indexOf(at)) {
            -1 -> (turns.firstOrNull() ?: at) to 1
            else -> if (n + 1 < at.times) at to n + 1 else turns[(i + 1) % turns.size] to 0
        }
    }
}
