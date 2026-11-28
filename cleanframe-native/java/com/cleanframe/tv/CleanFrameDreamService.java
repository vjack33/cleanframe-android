package com.cleanframe.tv;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.Color;
import android.graphics.Typeface;
import android.service.dreams.DreamService;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.ViewGroup;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextClock;
import android.widget.TextView;

import java.io.BufferedReader;
import java.io.File;
import java.io.FileReader;

public class CleanFrameDreamService extends DreamService {
    @Override
    public void onAttachedToWindow() {
        super.onAttachedToWindow();
        setInteractive(false);
        setFullscreen(true);
        setScreenBright(true);

        FrameLayout root = new FrameLayout(this);
        root.setBackgroundColor(Color.BLACK);

        ImageView imageView = new ImageView(this);
        imageView.setLayoutParams(new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT));
        imageView.setScaleType(ImageView.ScaleType.CENTER_CROP);

        File wallpaperFile = new File(getFilesDir(), "art_wallpaper.jpg");
        if (wallpaperFile.exists()) {
            Bitmap bmp = BitmapFactory.decodeFile(wallpaperFile.getAbsolutePath());
            if (bmp != null) {
                imageView.setImageBitmap(bmp);
            }
        }
        root.addView(imageView);

        String title = "CleanFrame Art Mode";
        String artist = "Curated 4K Gallery";
        File metaFile = new File(getFilesDir(), "art_meta.txt");
        if (metaFile.exists()) {
            try (BufferedReader br = new BufferedReader(new FileReader(metaFile))) {
                String t = br.readLine();
                String a = br.readLine();
                if (t != null && !t.isEmpty()) title = t;
                if (a != null && !a.isEmpty()) artist = a;
            } catch (Exception ignored) {}
        }

        // Subtle bottom-left Art Mode plaque
        LinearLayout plaque = new LinearLayout(this);
        plaque.setOrientation(LinearLayout.VERTICAL);
        FrameLayout.LayoutParams plaqueParams = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.BOTTOM | Gravity.START);
        plaqueParams.setMargins(64, 0, 0, 48);
        plaque.setLayoutParams(plaqueParams);

        TextView titleView = new TextView(this);
        titleView.setText(title);
        titleView.setTextColor(Color.WHITE);
        titleView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 20);
        titleView.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        titleView.setShadowLayer(8f, 0f, 2f, Color.argb(180, 0, 0, 0));
        plaque.addView(titleView);

        TextView artistView = new TextView(this);
        artistView.setText(artist);
        artistView.setTextColor(Color.argb(200, 255, 255, 255));
        artistView.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14);
        artistView.setShadowLayer(6f, 0f, 2f, Color.argb(180, 0, 0, 0));
        plaque.addView(artistView);

        root.addView(plaque);

        // Subtle top-left clock
        TextClock clock = new TextClock(this);
        clock.setFormat12Hour("h:mm");
        clock.setFormat24Hour("H:mm");
        clock.setTextColor(Color.argb(230, 255, 255, 255));
        clock.setTextSize(TypedValue.COMPLEX_UNIT_SP, 36);
        clock.setTypeface(Typeface.create("sans-serif-light", Typeface.NORMAL));
        clock.setShadowLayer(8f, 0f, 2f, Color.argb(160, 0, 0, 0));
        FrameLayout.LayoutParams clockParams = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT,
                ViewGroup.LayoutParams.WRAP_CONTENT,
                Gravity.TOP | Gravity.START);
        clockParams.setMargins(64, 40, 0, 0);
        clock.setLayoutParams(clockParams);
        root.addView(clock);

        setContentView(root);
    }
}

