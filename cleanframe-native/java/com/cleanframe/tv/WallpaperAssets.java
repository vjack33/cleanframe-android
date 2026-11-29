package com.cleanframe.tv;

import android.content.Context;
import android.content.res.AssetManager;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;

public class WallpaperAssets {

    public static byte[] loadAssetWallpaperRgba(Context context, String wpId, int targetW, int targetH) {
        if (context == null || wpId == null) return null;
        try {
            AssetManager am = context.getAssets();
            String assetPath = "wallpapers/" + wpId + ".jpg";
            byte[] encoded;
            try (InputStream is = am.open(assetPath);
                 ByteArrayOutputStream baos = new ByteArrayOutputStream()) {
                byte[] buf = new byte[32768];
                int n;
                while ((n = is.read(buf)) != -1) {
                    baos.write(buf, 0, n);
                }
                encoded = baos.toByteArray();
            }
            return decodeBytesToRgbaPacket(encoded, targetW, targetH);
        } catch (Exception ignored) {
            return null;
        }
    }

    public static byte[] loadFileWallpaperRgba(String path, int targetW, int targetH) {
        if (path == null) return null;
        try {
            File f = new File(path);
            if (!f.exists() || f.length() <= 0) return null;
            BitmapFactory.Options bounds = new BitmapFactory.Options();
            bounds.inJustDecodeBounds = true;
            BitmapFactory.decodeFile(path, bounds);
            if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null;

            byte[] pkt = decodeFileAtSize(path, bounds, targetW, targetH);
            if (pkt == null && (targetW > 1920 || targetH > 1080)) {
                pkt = decodeFileAtSize(path, bounds, 1920, 1080);
            }
            return pkt;
        } catch (Throwable ignored) {
            return null;
        }
    }

    private static byte[] decodeFileAtSize(String path, BitmapFactory.Options bounds, int targetW, int targetH) {
        Bitmap bmp = null;
        try {
            BitmapFactory.Options opts = new BitmapFactory.Options();
            opts.inPreferredConfig = Bitmap.Config.ARGB_8888;
            opts.inSampleSize = computeSampleSize(bounds.outWidth, bounds.outHeight, targetW, targetH);
            bmp = BitmapFactory.decodeFile(path, opts);
            return bitmapToRgbaPacket(bmp, targetW, targetH);
        } catch (Throwable ignored) {
            try { if (bmp != null && !bmp.isRecycled()) bmp.recycle(); } catch (Throwable ignored2) {}
            return null;
        }
    }

    public static void copyAssetArtAsync(final Context context, final String wpId, final String title, final String credit) {
        if (context == null || wpId == null) return;
        new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    File dir = context.getFilesDir();
                    if (!dir.exists()) dir.mkdirs();
                    try (InputStream is = context.getAssets().open("wallpapers/" + wpId + ".jpg");
                         FileOutputStream fos = new FileOutputStream(new File(dir, "art_wallpaper.jpg"))) {
                        byte[] buf = new byte[32768];
                        int n;
                        while ((n = is.read(buf)) != -1) {
                            fos.write(buf, 0, n);
                        }
                        fos.flush();
                    }
                    String meta = (title != null ? title : "") + "\n" + (credit != null ? credit : "") + "\n";
                    try (FileOutputStream mfos = new FileOutputStream(new File(dir, "art_meta.txt"))) {
                        mfos.write(meta.getBytes(StandardCharsets.UTF_8));
                        mfos.flush();
                    }
                } catch (Exception ignored) {
                }
            }
        }).start();
    }

    private static int computeSampleSize(int rawW, int rawH, int reqW, int reqH) {
        int inSample = 1;
        if (reqW <= 0 || reqH <= 0) return 1;
        while ((rawW / (inSample * 2)) >= reqW && (rawH / (inSample * 2)) >= reqH) {
            inSample *= 2;
        }
        return inSample;
    }

    private static byte[] decodeBytesToRgbaPacket(byte[] encoded, int targetW, int targetH) {
        BitmapFactory.Options bounds = new BitmapFactory.Options();
        bounds.inJustDecodeBounds = true;
        BitmapFactory.decodeByteArray(encoded, 0, encoded.length, bounds);
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return null;

        BitmapFactory.Options opts = new BitmapFactory.Options();
        opts.inPreferredConfig = Bitmap.Config.ARGB_8888;
        opts.inSampleSize = computeSampleSize(bounds.outWidth, bounds.outHeight, targetW, targetH);
        Bitmap bmp = BitmapFactory.decodeByteArray(encoded, 0, encoded.length, opts);
        return bitmapToRgbaPacket(bmp, targetW, targetH);
    }

    private static byte[] bitmapToRgbaPacket(Bitmap bmp, int targetW, int targetH) {
        if (bmp == null) return null;
        try {
            Bitmap argb = bmp;
            if (argb.getConfig() != Bitmap.Config.ARGB_8888) {
                argb = bmp.copy(Bitmap.Config.ARGB_8888, false);
                bmp.recycle();
                if (argb == null) return null;
            }
            if (targetW > 0 && targetH > 0 && (argb.getWidth() > targetW || argb.getHeight() > targetH)) {
                Bitmap scaled = Bitmap.createScaledBitmap(argb, targetW, targetH, true);
                if (scaled != argb) {
                    argb.recycle();
                    argb = scaled;
                }
            }
            int w = argb.getWidth();
            int h = argb.getHeight();
            int pixelBytes = w * h * 4;
            byte[] out = new byte[8 + pixelBytes];
            out[0] = (byte) (w & 0xFF);
            out[1] = (byte) ((w >> 8) & 0xFF);
            out[2] = (byte) ((w >> 16) & 0xFF);
            out[3] = (byte) ((w >> 24) & 0xFF);
            out[4] = (byte) (h & 0xFF);
            out[5] = (byte) ((h >> 8) & 0xFF);
            out[6] = (byte) ((h >> 16) & 0xFF);
            out[7] = (byte) ((h >> 24) & 0xFF);
            ByteBuffer bb = ByteBuffer.wrap(out, 8, pixelBytes);
            argb.copyPixelsToBuffer(bb);
            argb.recycle();
            return out;
        } catch (Throwable ignored) {
            try { if (bmp != null && !bmp.isRecycled()) bmp.recycle(); } catch (Throwable ignored2) {}
            return null;
        }
    }
}

