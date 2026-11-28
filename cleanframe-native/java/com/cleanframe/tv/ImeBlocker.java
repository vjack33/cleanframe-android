package com.cleanframe.tv;

import android.app.Activity;
import android.content.Context;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewTreeObserver;
import android.view.WindowManager;
import android.view.inputmethod.InputMethodManager;

public class ImeBlocker {
    private static boolean listenerInstalled = false;

    public static void block(final Activity activity) {
        if (activity == null) return;
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                applyFlagsAndDisableEditors(activity);
                if (!listenerInstalled) {
                    listenerInstalled = true;
                    final View decor = activity.getWindow().getDecorView();
                    decor.getViewTreeObserver().addOnWindowFocusChangeListener(
                            new ViewTreeObserver.OnWindowFocusChangeListener() {
                                @Override
                                public void onWindowFocusChanged(boolean hasFocus) {
                                    if (hasFocus) {
                                        applyFlagsAndDisableEditors(activity);
                                    }
                                }
                            });
                }
            }
        });
    }

    private static void applyFlagsAndDisableEditors(Activity activity) {
        try {
            activity.getWindow().addFlags(WindowManager.LayoutParams.FLAG_ALT_FOCUSABLE_IM);
            activity.getWindow().setSoftInputMode(
                    WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN
                    | WindowManager.LayoutParams.SOFT_INPUT_ADJUST_NOTHING);
            View decor = activity.getWindow().getDecorView();
            disableEditorViews(decor);
            InputMethodManager imm = (InputMethodManager) activity.getSystemService(Context.INPUT_METHOD_SERVICE);
            if (imm != null && decor.getWindowToken() != null) {
                imm.hideSoftInputFromWindow(decor.getWindowToken(), 0);
            }
        } catch (Exception ignored) {
        }
    }

    private static void disableEditorViews(View v) {
        if (v == null) return;
        if (v.getClass().getName().contains("SlintInputView")) {
            v.setFocusable(false);
            v.setFocusableInTouchMode(false);
            v.clearFocus();
        }
        if (v instanceof ViewGroup) {
            ViewGroup vg = (ViewGroup) v;
            for (int i = 0; i < vg.getChildCount(); i++) {
                disableEditorViews(vg.getChildAt(i));
            }
        }
    }
}

