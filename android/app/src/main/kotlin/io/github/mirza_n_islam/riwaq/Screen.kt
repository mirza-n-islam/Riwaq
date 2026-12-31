package io.github.mirza_n_islam.riwaq

import android.app.WallpaperManager
import android.content.ContentValues
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.ColorSpace
import android.graphics.ImageDecoder
import android.graphics.Paint
import android.graphics.Rect
import android.graphics.RectF
import android.hardware.display.DisplayManager
import android.net.Uri
import android.os.Build
import android.provider.MediaStore
import android.util.DisplayMetrics
import android.view.Display
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.io.InputStream
import java.text.Normalizer
import java.time.ZonedDateTime
import kotlin.math.max
import kotlin.math.min

/** Puts pictures on the phone's screens and takes in the person's own. */
object Screen {
    fun size(c: Context): Pair<Int, Int> {
        val m = DisplayMetrics()
        @Suppress("DEPRECATION")
        c.getSystemService(DisplayManager::class.java).getDisplay(Display.DEFAULT_DISPLAY).getRealMetrics(m)
        return min(m.widthPixels, m.heightPixels) to max(m.widthPixels, m.heightPixels)
    }

    /** The part of a [w] x [h] picture that fills [sw] x [sh]. [pan] is 0 to 100 from the near edge to the far one. */
    fun crop(w: Int, h: Int, sw: Int, sh: Int, pan: Int): Rect {
        val k = min(w / sw.toFloat(), h / sh.toFloat())
        val cw = (sw * k).toInt().coerceIn(1, w)
        val ch = (sh * k).toInt().coerceIn(1, h)
        val x = (w - cw) * pan.coerceIn(0, 100) / 100
        val y = (h - ch) / 2
        return Rect(x, y, x + cw, y + ch)
    }

    /** [target] is home, lock or both. */
    fun apply(c: Context, id: String, target: String, pan: Int) {
        val source = Store(c).open(id)?.use(InputStream::readPicture) ?: throw IllegalArgumentException("This picture is no longer on the phone.")
        val (sw, sh) = size(c)
        val out = Bitmap.createBitmap(sw, sh, Bitmap.Config.ARGB_8888)
        Canvas(out).drawBitmap(source, crop(source.width, source.height, sw, sh, pan), Rect(0, 0, sw, sh), Paint(Paint.FILTER_BITMAP_FLAG))
        source.recycle()
        val m = WallpaperManager.getInstance(c)
        if (!m.isWallpaperSupported || !m.isSetWallpaperAllowed) throw IllegalStateException("This phone does not allow apps to change the wallpaper.")
        val which = when (target) {
            "home" -> WallpaperManager.FLAG_SYSTEM
            "lock" -> WallpaperManager.FLAG_LOCK
            else -> WallpaperManager.FLAG_SYSTEM or WallpaperManager.FLAG_LOCK
        }
        m.setBitmap(out, null, true, which)
        out.recycle()
    }

    /** Saves a picture to the phone's gallery. With [verse] the words are drawn on it whole, in the same letters as the widget. Android 10 and later. */
    @android.annotation.TargetApi(29)
    fun save(c: Context, id: String, title: String, verse: JSONObject?) {
        val name = title.replace(Regex("[^\\p{L}\\p{N} ’'-]"), " ").trim().take(60).ifEmpty { "Riwaq" }
        val v = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, "$name.jpg")
            put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
            put(MediaStore.Images.Media.RELATIVE_PATH, "Pictures/Riwaq")
            put(MediaStore.Images.Media.IS_PENDING, 1)
        }
        val r = c.contentResolver
        val source = Store(c).open(id) ?: throw IllegalArgumentException("This picture is no longer on the phone.")
        val uri = r.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, v) ?: throw IllegalStateException("The gallery did not accept it.")
        try {
            r.openOutputStream(uri)!!.use { out ->
                source.use { if (verse == null) it.copyTo(out) else withWords(c, it.readPicture()!!, verse).compress(Bitmap.CompressFormat.JPEG, 94, out) }
            }
            r.update(uri, ContentValues().apply { put(MediaStore.Images.Media.IS_PENDING, 0) }, null, null)
        } catch (e: Exception) {
            r.delete(uri, null, null)
            throw e
        }
    }

    /** A copy of [picture] with one ayah or hadith in the middle, on a quiet panel. */
    fun withWords(c: Context, picture: Bitmap, verse: JSONObject): Bitmap {
        val out = picture.copy(Bitmap.Config.ARGB_8888, true)
        val w = out.width
        val wish = Wish(JSONObject().put("on", true).put("kinds", JSONArray(listOf("verse"))).put("verse", verse))
        val (words, _) = Words(c, wish, ZonedDateTime.now()).draw(w * 74 / 100, out.height * 60 / 100, w / 330f) ?: return out
        val edge = w * .05f
        val box = RectF((w - words.width) / 2f - edge, (out.height - words.height) / 2f - edge, (w + words.width) / 2f + edge, (out.height + words.height) / 2f + edge)
        with(Canvas(out)) {
            drawRoundRect(box, edge, edge, Paint(Paint.ANTI_ALIAS_FLAG).apply { color = 0x8C06120F.toInt() })
            drawBitmap(words, box.left + edge, box.top + edge, null)
        }
        return out
    }

    /** Copies a picture into Riwaq's own folder at screen size. The original is only read. */
    fun import(c: Context, uri: Uri, name: String): JSONObject {
        val (sw, sh) = size(c)
        var full = 0 to 0
        val big = decode(c, uri) { w, h -> full = w to h; min(1f, max(sw * 1.5f / w, sh.toFloat() / h)) }
        return keep(c, big, title(name), full)
    }

    /** The same for a picture that the page has made. */
    fun keep(c: Context, jpeg: ByteArray, title: String): JSONObject {
        val b = BitmapFactory.decodeByteArray(jpeg, 0, jpeg.size) ?: throw IllegalArgumentException("not a picture")
        return keep(c, b, title.take(60), b.width to b.height)
    }

    private fun keep(c: Context, big: Bitmap, title: String, full: Pair<Int, Int>): JSONObject {
        val id = "own" + System.currentTimeMillis()
        val dir = Store(c).ownDir
        fun write(b: Bitmap, f: String, q: Int) = File(dir, f).outputStream().use { b.compress(Bitmap.CompressFormat.JPEG, q, it) }
        write(big, "$id-p.jpg", 92)
        val small = Bitmap.createBitmap(300, 533, Bitmap.Config.ARGB_8888)
        Canvas(small).drawBitmap(big, crop(big.width, big.height, 300, 533, 50), RectF(0f, 0f, 300f, 533f), Paint(Paint.FILTER_BITMAP_FLAG))
        write(small, "$id-t.jpg", 80)
        return JSONObject().put("id", id).put("title", title).put("width", full.first).put("height", full.second).also { Store(c).addOwn(it) }
    }

    fun title(name: String) = Normalizer.normalize(name.substringBeforeLast('.'), Normalizer.Form.NFC)
        .replace(Regex("[_-]+"), " ").trim().take(40).ifEmpty { "My wallpaper" }

    private fun decode(c: Context, uri: Uri, scale: (Int, Int) -> Float): Bitmap {
        if (Build.VERSION.SDK_INT >= 28) {
            return ImageDecoder.decodeBitmap(ImageDecoder.createSource(c.contentResolver, uri)) { d, info, _ ->
                val k = scale(info.size.width, info.size.height)
                d.setTargetSize(max(1, (info.size.width * k).toInt()), max(1, (info.size.height * k).toInt()))
                d.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
                d.setTargetColorSpace(ColorSpace.get(ColorSpace.Named.SRGB))
            }
        }
        val o = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        c.contentResolver.openInputStream(uri)!!.use { BitmapFactory.decodeStream(it, null, o) }
        if (o.outWidth <= 0) throw IllegalArgumentException("not a picture")
        val k = scale(o.outWidth, o.outHeight)
        o.inJustDecodeBounds = false
        o.inSampleSize = max(1, Integer.highestOneBit((1 / k).toInt()))
        val b = c.contentResolver.openInputStream(uri)!!.use { BitmapFactory.decodeStream(it, null, o) } ?: throw IllegalArgumentException("not a picture")
        val turn = c.contentResolver.openInputStream(uri)!!.use {
            when (android.media.ExifInterface(it).getAttributeInt(android.media.ExifInterface.TAG_ORIENTATION, 1)) { 3 -> 180f; 6 -> 90f; 8 -> 270f; else -> 0f }
        }
        return if (turn == 0f) b else Bitmap.createBitmap(b, 0, 0, b.width, b.height, android.graphics.Matrix().apply { postRotate(turn) }, true)
    }
}

private fun InputStream.readPicture(): Bitmap? = BitmapFactory.decodeStream(this)
