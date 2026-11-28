package com.cleanframe.tv;

import android.content.Context;
import android.graphics.BitmapFactory;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;

public class WallpaperFetcher {
    private static volatile boolean isFetching = false;

    public static void fetchAsync(final Context context, final String source, final int index, final String category) {
        if (isFetching || context == null) return;
        isFetching = true;

        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    String imageUrl = null;
                    String fallbackUrl = null;
                    String title = "Live Wallpaper";
                    String credit = source;

                    if ("Bing Daily".equals(source)) {
                        int idx = Math.max(0, index % 7);
                        String apiUrl = "https://www.bing.com/HPImageArchive.aspx?format=js&idx=" + idx + "&n=1&mkt=en-US";
                        String jsonStr = downloadText(apiUrl);
                        if (jsonStr != null) {
                            JSONObject root = new JSONObject(jsonStr);
                            JSONArray images = root.optJSONArray("images");
                            if (images != null && images.length() > 0) {
                                JSONObject img = images.getJSONObject(0);
                                String urlBase = img.optString("urlbase", "");
                                String urlRel = img.optString("url", "");
                                if (!urlBase.isEmpty()) {
                                    imageUrl = "https://www.bing.com" + urlBase + "_UHD.jpg";
                                    fallbackUrl = "https://www.bing.com" + urlBase + "_1920x1080.jpg";
                                } else if (!urlRel.isEmpty()) {
                                    imageUrl = "https://www.bing.com" + urlRel;
                                }
                                String t = img.optString("title", "");
                                String cp = img.optString("copyright", "");
                                if (!t.isEmpty()) title = t;
                                if (!cp.isEmpty()) credit = cp;
                            }
                        }
                    } else {
                        String catLabel = (category != null && !category.isEmpty()) ? category : "Nature & Mist";
                        String query = categoryToQuery(catLabel);
                        String apiUrl = "https://wallhaven.cc/api/v1/search?q=" + query
                                + "&atleast=3840x2160&ratios=16x9,16x10&purity=100&sorting=random";
                        String jsonStr = downloadText(apiUrl);
                        if (jsonStr != null) {
                            JSONObject root = new JSONObject(jsonStr);
                            JSONArray data = root.optJSONArray("data");
                            if (data != null && data.length() > 0) {
                                int pick = Math.abs(index) % data.length();
                                JSONObject item = data.getJSONObject(pick);
                                imageUrl = item.optString("path", null);
                                String res = item.optString("resolution", "4K UHD");
                                title = catLabel + " · " + res;
                                credit = source + " · " + catLabel;
                            }
                        }
                        long seed = System.currentTimeMillis() / 1000L + index;
                        fallbackUrl = "https://picsum.photos/seed/cleanframe" + seed + "/3840/2160.jpg";
                        if (imageUrl == null || imageUrl.isEmpty()) {
                            imageUrl = fallbackUrl;
                            title = catLabel + " #" + ((seed % 900) + 100);
                            credit = source + " · 4K UHD";
                        }
                    }

                    if (imageUrl != null) {
                        byte[] imgBytes = downloadBytes(imageUrl);
                        if ((imgBytes == null || imgBytes.length <= 8192) && fallbackUrl != null) {
                            imgBytes = downloadBytes(fallbackUrl);
                        }
                        if (imgBytes != null && imgBytes.length > 8192) {
                            BitmapFactory.Options opts = new BitmapFactory.Options();
                            opts.inJustDecodeBounds = true;
                            BitmapFactory.decodeByteArray(imgBytes, 0, imgBytes.length, opts);
                            if (opts.outWidth >= 800 && opts.outHeight >= 450) {
                                File filesDir = context.getFilesDir();
                                if (!filesDir.exists()) filesDir.mkdirs();

                                writeFile(new File(filesDir, "live_wallpaper.jpg"), imgBytes);
                                writeFile(new File(filesDir, "art_wallpaper.jpg"), imgBytes);

                                String meta = title + "\n" + credit + "\n" + System.currentTimeMillis() + "\n";
                                byte[] metaBytes = meta.getBytes(StandardCharsets.UTF_8);
                                writeFile(new File(filesDir, "live_meta.txt"), metaBytes);
                                writeFile(new File(filesDir, "art_meta.txt"), metaBytes);
                            }
                        }
                    }
                } catch (Exception ignored) {
                } finally {
                    isFetching = false;
                }
            }
        }).start();
    }

    private static String categoryToQuery(String category) {
        if ("Architecture".equals(category)) return "architecture+cityscape+bridge";
        if ("Space & Night".equals(category)) return "space+stars+night+sky";
        if ("Ocean & Coast".equals(category)) return "ocean+coast+waves";
        if ("Mountains".equals(category)) return "mountains+alpine+peaks";
        if ("Minimalist".equals(category)) return "minimalist+landscape";
        return "forest+mist+nature";
    }

    private static String downloadText(String urlStr) {
        byte[] bytes = downloadBytes(urlStr);
        if (bytes == null) return null;
        return new String(bytes, StandardCharsets.UTF_8);
    }

    private static byte[] downloadBytes(String urlStr) {
        HttpURLConnection conn = null;
        try {
            URL url = new URL(urlStr);
            conn = (HttpURLConnection) url.openConnection();
            conn.setInstanceFollowRedirects(true);
            conn.setConnectTimeout(10000);
            conn.setReadTimeout(20000);
            conn.setRequestProperty("User-Agent", "CleanFrameTV/2.0");
            int code = conn.getResponseCode();
            if (code >= 200 && code < 400) {
                if (code >= 300) {
                    String loc = conn.getHeaderField("Location");
                    if (loc != null && !loc.isEmpty()) {
                        conn.disconnect();
                        return downloadBytes(loc);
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
            }
        } catch (Exception ignored) {
        } finally {
            if (conn != null) conn.disconnect();
        }
        return null;
    }

    private static void writeFile(File file, byte[] data) {
        try (FileOutputStream fos = new FileOutputStream(file)) {
            fos.write(data);
            fos.flush();
        } catch (Exception ignored) {}
    }
}
