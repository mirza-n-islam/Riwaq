package io.github.mirza_n_islam.riwaq

/** The dhikr counter: 33 of each and 34 of Allahu Akbar, as in Sahih Muslim 596, then the next one begins. The desktop app holds the same list. */
enum class Dhikr(val ar: String, val en: String, val meaning: String, val bn: String, val meaningBn: String) {
    subhan("سبحان الله", "SubhanAllah", "Glory be to Allah", "সুবহানাল্লাহ", "আল্লাহ পবিত্র"),
    hamd("الحمد لله", "Alhamdulillah", "All praise is for Allah", "আলহামদুলিল্লাহ", "সকল প্রশংসা আল্লাহর"),
    akbar("الله أكبر", "Allahu Akbar", "Allah is the Greatest", "আল্লাহু আকবার", "আল্লাহ সবচেয়ে মহান"),
    astaghfir("أستغفر الله", "Astaghfirullah", "I seek forgiveness from Allah", "আস্তাগফিরুল্লাহ", "আমি আল্লাহর কাছে ক্ষমা চাই");

    /** How often this one is said. */
    val times get() = if (this == akbar) 34 else 33

    companion object {
        fun of(key: String) = entries.find { it.name == key } ?: subhan

        /** One more. The last one brings the next of [turns], so the words to say now are always the ones on the widget. */
        fun next(at: Dhikr, n: Int, turns: List<Dhikr>): Pair<Dhikr, Int> = when (val i = turns.indexOf(at)) {
            -1 -> (turns.firstOrNull() ?: at) to 1
            else -> if (n + 1 < at.times) at to n + 1 else turns[(i + 1) % turns.size] to 0
        }
    }
}
