package com.cleanframe.tv;

import android.content.Context;
import android.graphics.BitmapFactory;
import android.util.Log;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;

public class WallpaperFetcher {
    private static final String TAG = "CleanFrameWP";
    private static final int MAX_BATCH_ITEMS = 16;
    private static final int MAX_FULL_CACHE = 8;

    private static final AtomicInteger BATCH_SEQ = new AtomicInteger(0);
    private static final AtomicInteger FULL_SEQ = new AtomicInteger(0);
    private static final ExecutorService THUMB_POOL = Executors.newFixedThreadPool(2);

    private static final class CatalogEntry {
        final String id;
        final String source;
        final String category;
        final String title;
        final String credit;
        final String thumbUrl;
        final String fullUrl;
        final String fallbackUrl;

        CatalogEntry(String id, String source, String category, String title, String credit,
                     String thumbUrl, String fullUrl, String fallbackUrl) {
            this.id = sanitize(id);
            this.source = sanitize(source);
            this.category = sanitize(category);
            this.title = sanitize(title);
            this.credit = sanitize(credit);
            this.thumbUrl = sanitize(thumbUrl);
            this.fullUrl = sanitize(fullUrl);
            this.fallbackUrl = sanitize(fallbackUrl);
        }

        private static String sanitize(String s) {
            if (s == null) return "";
            return s.replace('\t', ' ').replace('\n', ' ').replace('\r', ' ').trim();
        }
    }

    public static void fetchAsync(final Context context, final String source, final int index, final String category) {
        fetchBatchAsync(context, source, Math.max(1, index + 1), category, true);
    }

    public static void fetchBatchAsync(final Context context, final String source, final int page,
                                       final String category, final boolean applyFirst) {
        if (context == null) return;
        final int seq = BATCH_SEQ.incrementAndGet();

        new Thread(new Runnable() {
            @Override
            public void run() {
                // Debounce rapid D-pad Left/Right clicks on category & feed sliders
                try {
                    Thread.sleep(280);
                } catch (InterruptedException ignored) {
                }
                if (seq != BATCH_SEQ.get()) return;

                File filesDir = context.getFilesDir();
                if (!filesDir.exists()) filesDir.mkdirs();

                String srcLabel = (source != null && !source.isEmpty() && !"Built-in".equals(source))
                        ? source : "4K Categories";
                String rawCat = (category != null && !category.isEmpty()) ? category : "Nature & Mist";
                String batchCat = "Bing Daily".equals(srcLabel) ? "4K UHD"
                        : ("Unsplash".equals(srcLabel) ? "Curated" : rawCat);

                List<CatalogEntry> entries = new ArrayList<>();
                String errMsg = "";
                final AtomicInteger thumbsOk = new AtomicInteger(0);

                try {
                    Log.i(TAG, "Starting batch seq=" + seq + " src=" + srcLabel + " cat=" + rawCat + " page=" + page);
                    if ("Bing Daily".equals(srcLabel)) {
                        entries = fetchBingCatalog();
                    } else if ("Unsplash".equals(srcLabel)) {
                        entries = fetchUnsplashCatalog(page);
                    } else {
                        entries = fetchWallhavenCatalog(srcLabel, rawCat, page);
                    }
                    if (entries.isEmpty()) {
                        errMsg = "No wallpapers returned";
                    }
                    Log.i(TAG, "Fetched API entries=" + entries.size() + " for seq=" + seq);

                    if (seq != BATCH_SEQ.get()) return;

                    File thumbsDir = new File(filesDir, "fetched_thumbs");
                    if (!thumbsDir.exists()) thumbsDir.mkdirs();

                    if (!entries.isEmpty()) {
                        final Set<String> keepThumbs = new HashSet<>();
                        for (CatalogEntry e : entries) {
                            keepThumbs.add(e.id + ".jpg");
                        }
                        File[] existingThumbs = thumbsDir.listFiles();
                        if (existingThumbs != null) {
                            for (File f : existingThumbs) {
                                if (!keepThumbs.contains(f.getName())) {
                                    //noinspection ResultOfMethodCallIgnored
                                    f.delete();
                                }
                            }
                        }

                        // Expose catalog list immediately so the UI can show progressive image card loaders!
                        StringBuilder sb = new StringBuilder();
                        for (CatalogEntry e : entries) {
                            sb.append(e.id).append('\t')
                              .append(e.source).append('\t')
                              .append(e.category).append('\t')
                              .append(e.title).append('\t')
                              .append(e.credit).append('\t')
                              .append(e.thumbUrl).append('\t')
                              .append(e.fullUrl).append('\n');
                        }
                        writeAtomic(new File(filesDir, "fetched_catalog.txt"),
                                sb.toString().getBytes(StandardCharsets.UTF_8));

                        String loadingMeta = System.currentTimeMillis() + "\n"
                                + srcLabel + "\n"
                                + batchCat + "\n"
                                + entries.size() + "\n"
                                + errMsg + "\n"
                                + "loading\n";
                        writeAtomic(new File(filesDir, "fetched_batch_meta.txt"),
                                loadingMeta.getBytes(StandardCharsets.UTF_8));

                        final CountDownLatch latch = new CountDownLatch(entries.size());
                        for (final CatalogEntry entry : entries) {
                            THUMB_POOL.execute(new Runnable() {
                                @Override
                                public void run() {
                                    try {
                                        if (seq != BATCH_SEQ.get()) return;
                                        File thumbFile = new File(thumbsDir, entry.id + ".jpg");
                                        if (thumbFile.exists() && thumbFile.length() > 1024) {
                                            thumbsOk.incrementAndGet();
                                        } else {
                                            byte[] bytes = downloadBytes(entry.thumbUrl);
                                            if (bytes != null && bytes.length > 1024 && seq == BATCH_SEQ.get()) {
                                                writeAtomic(thumbFile, bytes);
                                                thumbsOk.incrementAndGet();
                                            }
                                        }
                                    } catch (Throwable t) {
                                        Log.w(TAG, "Thumb failed for " + entry.id + ": " + t.getMessage());
                                    } finally {
                                        latch.countDown();
                                    }
                                }
                            });
                        }
                        latch.await(15, TimeUnit.SECONDS);
                        Log.i(TAG, "Thumbs ready=" + thumbsOk.get() + "/" + entries.size() + " seq=" + seq);
                    }
                } catch (Throwable t) {
                    errMsg = "Network error";
                    Log.w(TAG, "Batch fetch error seq=" + seq + ": " + t.getMessage());
                } finally {
                    if (seq == BATCH_SEQ.get()) {
                        try {
                            String doneMeta = System.currentTimeMillis() + "\n"
                                    + srcLabel + "\n"
                                    + batchCat + "\n"
                                    + entries.size() + "\n"
                                    + errMsg + "\n"
                                    + "done\n";
                            writeAtomic(new File(filesDir, "fetched_batch_meta.txt"),
                                    doneMeta.getBytes(StandardCharsets.UTF_8));
                        } catch (Throwable ignored) {}
                    }
                }

                if (applyFirst && !entries.isEmpty() && seq == BATCH_SEQ.get()) {
                    CatalogEntry first = entries.get(0);
                    downloadFullInternal(context, first.id, first.fullUrl, first.fallbackUrl, first.title, first.credit, seq);
                }
            }
        }, "CleanFrameCatalogFetch").start();
    }

    public static void downloadFullAsync(final Context context, final String id, final String fullUrl,
                                         final String fallbackUrl, final String title, final String credit) {
        if (context == null || id == null || id.isEmpty()) return;
        final int seq = FULL_SEQ.incrementAndGet();

        new Thread(new Runnable() {
            @Override
            public void run() {
                if (seq != FULL_SEQ.get()) return;
                downloadFullInternal(context, id, fullUrl, fallbackUrl, title, credit, 0);
            }
        }, "CleanFrameFullWallpaper").start();
    }

    private static void downloadFullInternal(Context context, String id, String fullUrl, String fallbackUrl,
                                             String title, String credit, int expectedBatchSeq) {
        try {
            File filesDir = context.getFilesDir();
            if (!filesDir.exists()) filesDir.mkdirs();
            File fullDir = new File(filesDir, "fetched_full");
            if (!fullDir.exists()) fullDir.mkdirs();

            File cachedFull = new File(fullDir, id + ".jpg");
            byte[] imgBytes = null;

            if (cachedFull.exists() && cachedFull.length() > 8192) {
                imgBytes = readFileBytes(cachedFull);
            } else {
                if (fullUrl != null && !fullUrl.isEmpty()) {
                    imgBytes = downloadBytes(fullUrl);
                }
                if ((imgBytes == null || imgBytes.length <= 8192) && fallbackUrl != null && !fallbackUrl.isEmpty()) {
                    imgBytes = downloadBytes(fallbackUrl);
                }
                if (imgBytes != null && imgBytes.length > 8192) {
                    BitmapFactory.Options opts = new BitmapFactory.Options();
                    opts.inJustDecodeBounds = true;
                    BitmapFactory.decodeByteArray(imgBytes, 0, imgBytes.length, opts);
                    if (opts.outWidth >= 800 && opts.outHeight >= 450) {
                        writeAtomic(cachedFull, imgBytes);
                        pruneFullCache(fullDir, cachedFull.getName());
                    } else {
                        imgBytes = null;
                    }
                }
            }

            if (expectedBatchSeq > 0 && expectedBatchSeq != BATCH_SEQ.get()) {
                return;
            }

            if (imgBytes != null && imgBytes.length > 8192) {
                writeAtomic(new File(filesDir, "live_wallpaper.jpg"), imgBytes);
                writeAtomic(new File(filesDir, "art_wallpaper.jpg"), imgBytes);

                String safeTitle = (title != null && !title.isEmpty()) ? title : "4K Wallpaper";
                String safeCredit = (credit != null && !credit.isEmpty()) ? credit : "4K UHD";
                String meta = safeTitle + "\n" + safeCredit + "\n" + System.currentTimeMillis() + "\n" + id + "\n";
                byte[] metaBytes = meta.getBytes(StandardCharsets.UTF_8);
                writeAtomic(new File(filesDir, "live_meta.txt"), metaBytes);
                writeAtomic(new File(filesDir, "art_meta.txt"), metaBytes);
                Log.i(TAG, "Applied full wallpaper id=" + id + " bytes=" + imgBytes.length);
            }
        } catch (Throwable t) {
            Log.w(TAG, "Full wallpaper error for " + id + ": " + t.getMessage());
        }
    }

    private static List<CatalogEntry> fetchBingCatalog() {
        List<CatalogEntry> list = new ArrayList<>();
        Set<String> seen = new HashSet<>();
        int[] offsets = {0, 7};
        for (int idx : offsets) {
            String apiUrl = "https://www.bing.com/HPImageArchive.aspx?format=js&idx=" + idx + "&n=8&mkt=en-US";
            String jsonStr = downloadText(apiUrl);
            if (jsonStr == null) continue;
            try {
                JSONObject root = new JSONObject(jsonStr);
                JSONArray images = root.optJSONArray("images");
                if (images == null) continue;
                for (int i = 0; i < images.length() && list.size() < MAX_BATCH_ITEMS; i++) {
                    JSONObject img = images.getJSONObject(i);
                    String urlBase = img.optString("urlbase", "");
                    if (urlBase.isEmpty() || !seen.add(urlBase)) continue;
                    String dateId = img.optString("startdate", String.valueOf(list.size()));
                    String title = img.optString("title", "Bing Daily");
                    String credit = img.optString("copyright", "Bing Daily 4K UHD");
                    if (title.isEmpty()) title = "Bing Daily";
                    String thumbUrl = "https://www.bing.com" + urlBase + "_800x480.jpg";
                    String fullUrl = "https://www.bing.com" + urlBase + "_UHD.jpg";
                    String fallbackUrl = "https://www.bing.com" + urlBase + "_1920x1080.jpg";
                    list.add(new CatalogEntry("bing_" + dateId, "Bing Daily", "Bing Daily",
                            title, credit, thumbUrl, fullUrl, fallbackUrl));
                }
            } catch (Exception ignored) {
            }
        }
        return list;
    }

    private static List<CatalogEntry> fetchWallhavenCatalog(String srcLabel, String catLabel, int page) {
        List<CatalogEntry> list = new ArrayList<>();
        String q = categoryToQuery(catLabel);
        int whPage = Math.max(1, ((page - 1) % 6) + 1);
        String apiUrl = "https://wallhaven.cc/api/v1/search?q=" + q
                + "&categories=100&atleast=3840x2160&ratios=16x9,16x10&purity=100&sorting=toplist&topRange=1y&page=" + whPage;
        String jsonStr = downloadText(apiUrl);
        if (jsonStr == null && whPage > 1) {
            apiUrl = "https://wallhaven.cc/api/v1/search?q=" + q
                    + "&categories=100&atleast=3840x2160&ratios=16x9,16x10&purity=100&sorting=toplist&topRange=1y&page=1";
            jsonStr = downloadText(apiUrl);
        }
        if (jsonStr != null) {
            try {
                JSONObject root = new JSONObject(jsonStr);
                JSONArray data = root.optJSONArray("data");
                if (data != null) {
                    for (int i = 0; i < data.length() && list.size() < MAX_BATCH_ITEMS; i++) {
                        JSONObject item = data.getJSONObject(i);
                        String id = item.optString("id", String.valueOf(i));
                        String fullUrl = item.optString("path", "");
                        JSONObject thumbs = item.optJSONObject("thumbs");
                        String thumbUrl = thumbs != null ? thumbs.optString("large", "") : "";
                        if (thumbUrl.isEmpty() && thumbs != null) thumbUrl = thumbs.optString("small", "");
                        if (fullUrl.isEmpty() || thumbUrl.isEmpty()) continue;
                        String res = item.optString("resolution", "3840x2160");
                        int favs = item.optInt("favorites", 0);
                        String title = catLabel + " · " + res + " (#" + (list.size() + 1) + ")";
                        String credit = favs > 0
                                ? ("4K UHD · " + favs + " favorites · Wallhaven")
                                : (srcLabel + " · " + res);
                        list.add(new CatalogEntry("wh_" + id, srcLabel, catLabel,
                                title, credit, thumbUrl, fullUrl, ""));
                    }
                }
            } catch (Exception ignored) {
            }
        }
        if (list.isEmpty()) {
            return fetchUnsplashCatalog(page);
        }
        return list;
    }

    private static List<CatalogEntry> fetchUnsplashCatalog(int page) {
        List<CatalogEntry> list = new ArrayList<>();
        int p = Math.max(2, ((page - 1) % 8) + 2);
        String apiUrl = "https://picsum.photos/v2/list?page=" + p + "&limit=24";
        String jsonStr = downloadText(apiUrl);
        if (jsonStr != null) {
            try {
                JSONArray arr = new JSONArray(jsonStr);
                for (int i = 0; i < arr.length() && list.size() < MAX_BATCH_ITEMS; i++) {
                    JSONObject item = arr.getJSONObject(i);
                    int w = item.optInt("width", 0);
                    int h = item.optInt("height", 0);
                    if (w < 1920 || w <= h) continue;
                    String pid = item.optString("id", "");
                    if (pid.isEmpty()) continue;
                    String author = item.optString("author", "Unsplash Contributor");
                    String thumbUrl = "https://picsum.photos/id/" + pid + "/640/360.jpg";
                    String fullUrl = "https://picsum.photos/id/" + pid + "/3840/2160.jpg";
                    list.add(new CatalogEntry("un_" + pid, "Unsplash", "Curated",
                            "Photo by " + author,
                            "Unsplash · 4K UHD (" + w + "×" + h + ")",
                            thumbUrl, fullUrl, ""));
                }
            } catch (Exception ignored) {
            }
        }
        return list;
    }

    private static void pruneFullCache(File fullDir, String keepName) {
        File[] files = fullDir.listFiles();
        if (files == null || files.length <= MAX_FULL_CACHE) return;
        Arrays.sort(files, new Comparator<File>() {
            @Override
            public int compare(File a, File b) {
                return Long.compare(a.lastModified(), b.lastModified());
            }
        });
        int toDelete = files.length - MAX_FULL_CACHE;
        for (File f : files) {
            if (toDelete <= 0) break;
            if (!f.getName().equals(keepName)) {
                //noinspection ResultOfMethodCallIgnored
                f.delete();
                toDelete--;
            }
        }
    }

    private static String categoryToQuery(String category) {
        if ("Architecture".equals(category)) return "architecture";
        if ("Space & Night".equals(category)) return "space";
        if ("Ocean & Coast".equals(category)) return "ocean";
        if ("Mountains".equals(category)) return "mountains";
        if ("Minimalist".equals(category)) return "minimalist";
        return "nature";
    }

    private static String downloadText(String urlStr) {
        byte[] bytes = downloadBytes(urlStr);
        if (bytes == null) return null;
        return new String(bytes, StandardCharsets.UTF_8);
    }

    private static byte[] downloadBytes(String urlStr) {
        return downloadBytesWithRedirects(urlStr, 0);
    }

    private static byte[] downloadBytesWithRedirects(String urlStr, int depth) {
        if (urlStr == null || urlStr.isEmpty() || depth > 4) return null;
        HttpURLConnection conn = null;
        try {
            URL url = new URL(urlStr);
            conn = (HttpURLConnection) url.openConnection();
            conn.setInstanceFollowRedirects(true);
            conn.setConnectTimeout(8000);
            conn.setReadTimeout(12000);
            conn.setRequestProperty("User-Agent", "CleanFrameTV/2.0");
            int code = conn.getResponseCode();
            if (code >= 200 && code < 400) {
                if (code >= 300) {
                    String loc = conn.getHeaderField("Location");
                    if (loc != null && !loc.isEmpty()) {
                        String nextUrl = new URL(url, loc).toString();
                        conn.disconnect();
                        return downloadBytesWithRedirects(nextUrl, depth + 1);
                    }
                }
                try (InputStream is = conn.getInputStream();
                     ByteArrayOutputStream baos = new ByteArrayOutputStream()) {
                    byte[] buf = new byte[16384];
                    int n;
                    while ((n = is.read(buf)) != -1) {
                        baos.write(buf, 0, n);
                    }
                    return baos.toByteArray();
                }
            } else {
                Log.w(TAG, "HTTP " + code + " for " + urlStr);
            }
        } catch (Throwable t) {
            Log.w(TAG, "HTTP error for " + urlStr + ": " + t.getMessage());
        } finally {
            if (conn != null) conn.disconnect();
        }
        return null;
    }

    private static byte[] readFileBytes(File file) {
        try (java.io.FileInputStream fis = new java.io.FileInputStream(file);
             ByteArrayOutputStream baos = new ByteArrayOutputStream()) {
            byte[] buf = new byte[16384];
            int n;
            while ((n = fis.read(buf)) != -1) {
                baos.write(buf, 0, n);
            }
            return baos.toByteArray();
        } catch (Exception ignored) {
            return null;
        }
    }

    private static void writeAtomic(File file, byte[] data) {
        File tmp = new File(file.getParentFile(), file.getName() + ".tmp");
        try (FileOutputStream fos = new FileOutputStream(tmp)) {
            fos.write(data);
            fos.flush();
        } catch (Exception ignored) {
            return;
        }
        if (!tmp.renameTo(file)) {
            try (FileOutputStream fos = new FileOutputStream(file)) {
                fos.write(data);
                fos.flush();
            } catch (Exception ignored) {}
            //noinspection ResultOfMethodCallIgnored
            tmp.delete();
        }
    }
}
